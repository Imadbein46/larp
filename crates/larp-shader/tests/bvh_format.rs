//! The node-test format definitions of `larp_shader::bvh`: values the lowering of
//! `image_bvh_intersect_ray` and the replacement of the structure builder both rely on.
//!
//! An integration test, so that no file of the translator's own sources
//! (`larp_shader::sources`, the identity of the translations kept on disk) changes.

use larp_shader::bvh::{MISS, TRIANGLE_VERTICES, vertex_map};

/// The four packed maps are the ones the format's public descriptions give.
#[test]
fn vertex_maps_match_the_documented_values() {
    assert_eq!(
        [vertex_map(0), vertex_map(1), vertex_map(2), vertex_map(3)],
        [0x210, 0x231, 0x432, 0x042]
    );
}

/// A triangle number is taken modulo four: only its low two bits count.
#[test]
fn the_triangle_number_wraps_at_four() {
    for k in 0..4 {
        assert_eq!(vertex_map(k + 4), vertex_map(k));
        assert_eq!(vertex_map(k | 0xFFFF_FFFC), vertex_map(k));
    }
}

/// Each triangle names three different vertices of the node's five, and between
/// them the four triangles use all five.
#[test]
fn triangles_use_three_distinct_vertices_and_cover_all_five() {
    let mut used = [false; 5];
    for tri in TRIANGLE_VERTICES {
        assert!(tri.iter().all(|&v| v < 5));
        assert!(tri[0] != tri[1] && tri[1] != tri[2] && tri[0] != tri[2]);
        for v in tri {
            used[v as usize] = true;
        }
    }
    assert_eq!(used, [true; 5]);
}

/// A triangle the ray misses returns +infinity, 1.0, 0 and 0 (bits compared: the
/// zeros are positive zeros).
#[test]
fn a_missed_triangle_returns_infinity_one_zero_zero() {
    assert!(MISS[0].is_infinite() && MISS[0].is_sign_positive());
    assert_eq!(MISS[1].to_bits(), 1.0f32.to_bits());
    assert_eq!(MISS[2].to_bits(), 0);
    assert_eq!(MISS[3].to_bits(), 0);
}
