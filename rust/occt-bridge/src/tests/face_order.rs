//! Result topology order must not change between calls.
//!
//! `fused_pads.brep` is the `joined` output of
//! `tools/model/stable-sketch-references.request.json`: two extruded pads
//! fused with a boss. OCCT's hollow and offset returned its faces in a
//! different order on almost every call. Each case reloads the fixture, so
//! the input's topology is new every call, as in a real rebuild, and shifts
//! the heap first, since OCCT's order followed memory addresses.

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
