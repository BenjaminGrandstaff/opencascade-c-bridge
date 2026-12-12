//! Result topology order must not change between calls.
//!
//! `fused_pads.brep` is the `joined` output of
//! `tools/model/stable-sketch-references.request.json`: two extruded pads
//! fused with a boss. OCCT's hollow and offset returned its faces in a
//! different order on almost every call. Each case reloads the fixture, so
//! the input's topology is new every call, as in a real rebuild, and shifts
//! the heap first, since OCCT's order followed memory addresses.
//!
//! The bridge now stores every operation result that is new topology with its
//! faces in a geometric order, so the order follows from the shape alone: the
//! last test builds the same shapes in different ways and expects one order.

use super::*;

const CALLS: usize = 6;

/// Bounds of every face, edge, and vertex, in result order, to 1e-6.
type Fingerprint = Vec<[i64; 6]>;

fn fingerprint(session: &Session, shape: &Shape<'_>) -> Fingerprint {
    let mut print = Vec::new();
    for kind in [ShapeType::Face, ShapeType::Edge, ShapeType::Vertex] {
        for part in session.subshapes(shape, kind).unwrap() {
            let b = session.bounds(&part).unwrap();
            print.push(
                [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z]
                    .map(|value| (value * 1e6).round() as i64),
            );
        }
    }
    print
}

/// Runs `operation` on a freshly loaded fixture `CALLS` times, each after a
/// different heap shift, and asserts every result has the same order.
fn assert_stable_order(
    name: &str,
    operation: impl for<'s> Fn(&'s Session, &Shape<'s>) -> Result<Shape<'s>, BridgeError>,
) {
    let prints: Vec<Fingerprint> = (0..CALLS)
        .map(|call| {
            let shift: Vec<Box<[u8]>> = (0..call * 37)
                .map(|i| vec![0; 8 + (i * 53) % 300].into_boxed_slice())
                .collect();
            let session = Session::new().unwrap();
            let input = session.load_brep(fixture("fused_pads.brep")).unwrap();
            let result = operation(&session, &input)
                .unwrap_or_else(|error| panic!("{name} failed: {error:?}"));
            drop(shift);
            fingerprint(&session, &result)
        })
        .collect();
    for (call, print) in prints.iter().enumerate().skip(1) {
        assert!(
            *print == prints[0],
            "{name}: call {call} ordered its faces, edges, or vertices differently from call 0"
        );
    }
}

fn face<'s>(session: &'s Session, shape: &Shape<'_>, index: usize) -> Shape<'s> {
    session.subshape(shape, ShapeType::Face, index).unwrap()
}

/// The pads' underside, centred at (10, 5, 0).
fn bottom<'s>(session: &'s Session, shape: &Shape<'_>) -> Shape<'s> {
    session
        .subshapes(shape, ShapeType::Face)
        .unwrap()
        .into_iter()
        .find(|face| {
            let c = session.center_of_mass(face).unwrap();
            (c.x - 10.0).abs() < 1e-6 && (c.y - 5.0).abs() < 1e-6 && c.z.abs() < 1e-6
        })
        .unwrap()
}

#[test]
fn hollow_and_offset_order_their_results() {
    assert_stable_order("hollow", |s, input| {
        s.hollow(input, &[&bottom(s, input)], -0.2, 1e-4)
    });
    assert_stable_order("offset outward", |s, input| s.offset(input, 0.3, 1e-4));
    assert_stable_order("offset inward", |s, input| s.offset(input, -0.15, 1e-4));
}

#[test]
fn other_offset_operations_keep_one_order() {
    assert_stable_order("thicken shell", |s, input| {
        s.thicken(&s.subshape(input, ShapeType::Shell, 0)?, 0.3, false, 1e-4)
    });
    assert_stable_order("thicken shell symmetric", |s, input| {
        s.thicken(&s.subshape(input, ShapeType::Shell, 0)?, 0.2, true, 1e-4)
    });
    assert_stable_order("thicken face", |s, input| {
        s.thicken(&face(s, input, 0), 0.3, false, 1e-4)
    });
    assert_stable_order("offset faces", |s, input| {
        s.offset_faces(input, &[(&face(s, input, 0), 0.25)], 1e-4)
    });
    assert_stable_order("draft", |s, input| {
        let z = Vec3::new(0.0, 0.0, 1.0);
        s.draft(
            input,
            &[&face(s, input, 0)],
            DraftOptions {
                neutral_origin: Vec3::new(0.0, 0.0, 0.0),
                neutral_normal: z,
                pull_direction: z,
                angle_radians: 0.05,
            },
        )
    });
    assert_stable_order("remove faces", |s, input| {
        s.remove_faces(input, &[&face(s, input, 2)])
    });
}

#[test]
fn unify_sew_and_make_solid_keep_one_order() {
    assert_stable_order("unify", |s, input| s.unify_same_domain(input, 1e-6, 1e-4));
    assert_stable_order("sew", |s, input| {
        let faces = s.subshapes(input, ShapeType::Face)?;
        s.sew(&faces.iter().collect::<Vec<_>>(), 1e-6)
    });
    assert_stable_order("make solid", |s, input| {
        s.make_solid_from_shells(&[&s.subshape(input, ShapeType::Shell, 0)?])
    });
}

/// Bounds of every face, in result order, to 1e-6.
fn face_bounds(session: &Session, shape: &Shape<'_>) -> Vec<[i64; 6]> {
    session
        .subshapes(shape, ShapeType::Face)
        .unwrap()
        .iter()
        .map(|face| {
            let b = session.bounds(face).unwrap();
            [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z]
                .map(|value| (value * 1e6).round() as i64)
        })
        .collect()
}

#[test]
fn the_same_shape_built_two_ways_has_one_face_order() {
    let s = Session::new().unwrap();
    let block = s
        .create_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(20.0, 10.0, 4.0))
        .unwrap();
    let post = s
        .create_cylinder(Vec3::new(6.0, 5.0, 2.0), Vec3::new(0.0, 0.0, 1.0), 2.5, 6.0)
        .unwrap();
    let assert_same = |name: &str, left: &Shape<'_>, right: &Shape<'_>| {
        let (left, right) = (face_bounds(&s, left), face_bounds(&s, right));
        assert!(left.len() > 6, "{name}: too few faces to test order");
        assert!(
            left == right,
            "{name}: the two constructions order their faces differently"
        );
    };

    // Boolean argument order.
    let fused = s.fuse(&block, &post).unwrap();
    assert_same("fuse", &fused, &s.fuse(&post, &block).unwrap());
    assert_same(
        "common",
        &s.common(&fused, &block).unwrap(),
        &s.common(&block, &fused).unwrap(),
    );

    // Fillet edges given in opposite orders.
    let edges = s.subshapes(&fused, ShapeType::Edge).unwrap();
    let vertical: Vec<&Shape<'_>> = edges
        .iter()
        .filter(|edge| {
            let b = s.bounds(edge).unwrap();
            // At the block's corners; the post's seam is vertical too.
            let corner = |low: f64, high: f64, ends: [f64; 2]| {
                high - low < 1e-3 && ends.iter().any(|end| (low - end).abs() < 1e-3)
            };
            (b.max.z - b.min.z - 4.0).abs() < 1e-3
                && corner(b.min.x, b.max.x, [0.0, 20.0])
                && corner(b.min.y, b.max.y, [0.0, 10.0])
        })
        .collect();
    assert_eq!(vertical.len(), 4, "the block's four vertical edges");
    let reversed: Vec<&Shape<'_>> = vertical.iter().rev().copied().collect();
    assert_same(
        "fillet",
        &s.fillet(&fused, &vertical, 1.0).unwrap(),
        &s.fillet(&fused, &reversed, 1.0).unwrap(),
    );

    // Sewing faces given in opposite orders.
    let faces = s.subshapes(&fused, ShapeType::Face).unwrap();
    let forward: Vec<&Shape<'_>> = faces.iter().collect();
    let backward: Vec<&Shape<'_>> = faces.iter().rev().collect();
    assert_same(
        "sew",
        &s.sew(&forward, 1e-6).unwrap(),
        &s.sew(&backward, 1e-6).unwrap(),
    );
}
