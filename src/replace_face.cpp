/* Replace a mounting face by trimming a solid to an explicitly supplied plane. */

#include "bridge_internal.hpp"

#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepPrimAPI_MakeHalfSpace.hxx>
#include <Precision.hxx>
#include <TopExp.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Solid.hxx>
#include <gp_Pln.hxx>

#include <cmath>
#include <optional>

using namespace occt_bridge_internal;

namespace {

std::optional<gp_Pln> face_plane(const TopoDS_Shape& face) {
    BRepAdaptor_Surface surface(TopoDS::Face(face));
    if (surface.GetType() == GeomAbs_Plane) {
        return surface.Plane();
    }
    return std::nullopt;
}

bool shares_edge(const TopoDS_Shape& face, const TopTools_IndexedMapOfShape& edges) {
    for (TopExp_Explorer edge(face, TopAbs_EDGE); edge.More(); edge.Next()) {
        if (edges.Contains(edge.Current())) {
            return true;
        }
    }
    return false;
}

/* Match every other face to exactly one result face. Only the target's
 * neighbors may have been trimmed; disallow merging or clipping unrelated faces.
 */
bool retain_faces(
    const std::vector<occt_bridge_history_entry>& history,
    const TopoDS_Shape& selected,
    const TopTools_IndexedMapOfShape& result,
    TopTools_IndexedMapOfShape& retained) {
    TopTools_IndexedMapOfShape neighbors;
    TopExp::MapShapes(selected, TopAbs_EDGE, neighbors);
    for (const auto& entry : history) {
        if (entry.source.IsSame(selected)) {
            if (!entry.deleted || result.Contains(selected) || !entry.modified.empty()) {
                return false;
            }
        } else if (entry.source.ShapeType() == TopAbs_FACE) {
            if (result.Contains(entry.source)) {
                retained.Add(entry.source);
            } else if (!entry.deleted && entry.modified.size() == 1
                && result.Contains(entry.modified.front()) && shares_edge(entry.source, neighbors)) {
                if (retained.Contains(entry.modified.front())) {
                    return false;
                }
                retained.Add(entry.modified.front());
            } else {
                return false;
            }
        }
    }
    return retained.Extent() + 1 == result.Extent();
}

occt_bridge_status_t trim_to_plane(
    occt_bridge_session_t* session,
    const TopoDS_Shape& input,
    const TopoDS_Shape& selected,
    const gp_Pln& plane,
    occt_bridge_shape_id_t* out_shape) {
    const TopoDS_Face boundary = BRepBuilderAPI_MakeFace(plane).Face();
    const gp_Vec inward(plane.Axis().Direction().Reversed());
    const TopoDS_Solid half_space = BRepPrimAPI_MakeHalfSpace(boundary, plane.Location().Translated(inward)).Solid();

    BRepAlgoAPI_Common trim;
    TopTools_ListOfShape arguments;
    TopTools_ListOfShape tools;
    arguments.Append(input);
    tools.Append(half_space);
    trim.SetArguments(arguments);
    trim.SetTools(tools);
    trim.SetNonDestructive(true);
    trim.SetToFillHistory(true);
    trim.Build();
    if (!trim.IsDone() || trim.HasErrors() || trim.Shape().IsNull()
        || ordered(trim.Shape(), TopAbs_SOLID).Extent() != 1) {
        return fail(session, OCCT_BRIDGE_INVALID_GEOMETRY, "replacement plane must leave one connected solid");
    }

    const auto faces = ordered(trim.Shape(), TopAbs_FACE);
    auto history = collect_history(trim, {&input});
    TopTools_IndexedMapOfShape retained;
    if (!retain_faces(history, selected, faces, retained)) {
        return fail(session, OCCT_BRIDGE_INVALID_GEOMETRY,
            "replacement must remove the selected face completely and trim only adjacent faces");
    }
    for (int index = 1; index <= faces.Extent(); ++index) {
        const TopoDS_Shape& candidate = faces(index);
        if (retained.Contains(candidate)) {
            continue;
        }
        const auto surface = face_plane(candidate);
        if (!surface || surface->Distance(plane.Location()) > Precision::Confusion()
            || !surface->Axis().Direction().IsParallel(plane.Axis().Direction(), Precision::Angular())) {
            return fail(session, OCCT_BRIDGE_INVALID_GEOMETRY, "replacement did not yield a face on the requested plane");
        }
        for (auto& entry : history) {
            if (entry.source.IsSame(selected)) {
                entry.modified = {candidate};
                entry.deleted = false;
                break;
            }
        }
    }
    TopoDS_Shape result = order_faces(trim.Shape(), &history);
    const auto status = check_result(session, "replace planar face", result, &history);
    if (status != OCCT_BRIDGE_OK) {
        return status;
    }
    return store_shape_with_entries(session, result, out_shape, std::move(history));
}

}  // namespace

extern "C" occt_bridge_status_t occt_bridge_replace_planar_face(
    occt_bridge_session_t* session, occt_bridge_shape_id_t shape, occt_bridge_shape_id_t face,
    occt_bridge_vec3_t origin, occt_bridge_vec3_t normal, occt_bridge_shape_id_t* out_shape) {
    return guarded(session, [&] {
        if (out_shape == nullptr) {
            return fail(session, OCCT_BRIDGE_INVALID_ARGUMENT, "out_shape is null");
        }
        *out_shape = OCCT_BRIDGE_INVALID_SHAPE_ID;
        const double magnitude = std::hypot(normal.x, normal.y, normal.z);
        if (!finite(origin) || !std::isfinite(magnitude) || magnitude == 0.0) {
            return fail(session, OCCT_BRIDGE_INVALID_ARGUMENT, "replacement plane needs a finite origin and nonzero normal");
        }
        const TopoDS_Shape* input = find_shape(session, shape);
        const TopoDS_Shape* selected = find_shape(session, face);
        if (input == nullptr || selected == nullptr) {
            return fail(session, OCCT_BRIDGE_SHAPE_NOT_FOUND, "replacement solid or face was not found");
        }
        const auto faces = ordered(*input, TopAbs_FACE);
        const int index = faces.FindIndex(*selected);
        if (index == 0 || ordered(*input, TopAbs_SOLID).Extent() != 1) {
            return fail(session, OCCT_BRIDGE_INVALID_GEOMETRY, "replace planar face needs one face of a single solid");
        }
        const TopoDS_Shape& target = faces(index);
        const auto original = face_plane(target);
        if (!original) {
            return fail(session, OCCT_BRIDGE_INVALID_GEOMETRY, "selected face is not planar");
        }
        gp_Dir outward = original->Axis().Direction();
        if (target.Orientation() == TopAbs_REVERSED) {
            outward.Reverse();
        }
        gp_Dir direction(normal.x / magnitude, normal.y / magnitude, normal.z / magnitude);
        const double alignment = direction.Dot(outward);
        if (std::abs(alignment) <= Precision::Angular()) {
            return fail(session, OCCT_BRIDGE_INVALID_GEOMETRY, "replacement plane must face the selected side of the solid");
        }
        if (alignment < 0) {
            direction.Reverse();
        }
        return trim_to_plane(session, *input, target, gp_Pln(to_point(origin), direction), out_shape);
    });
}
