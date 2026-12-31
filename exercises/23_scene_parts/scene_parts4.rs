//! scene_parts4 -- "Four Corners and a Hammer"
//!
//! The carpenter built a flat: a rectangular wall of scenery. The audience sees
//! nothing at all. From backstage, half of it is clearly visible.
//!
//! A `Mesh` is a bag of numbers. There is a list of VERTICES, with one value per
//! vertex for each attribute (position, normal, texture coordinate, ..), and a list
//! of INDICES into it. In a `TriangleList`, every three indices make a triangle.
//!
//! The order of the three matters. Seen from its front, a triangle runs
//! COUNTER-CLOCKWISE. Its back is normally not drawn at all:
//!
//! ```text
//!     2                  2
//!     | \                | \
//!     0 - 1              0 - 1
//!   [0, 1, 2]          [0, 2, 1]
//!   faces you          faces away from you
//! ```
//!
//! NORMALS say which way the surface faces, for lighting. Without them a lit mesh
//! has no shading. Bevy can work them out from the triangles, once those exist:
//! `mesh.with_computed_normals()`.
//!
//! For common shapes you need none of this: primitives can become meshes, and
//! a mesh can be moved: `Mesh::from(Sphere::new(1.0)).translated_by(Vec3::Y * 3.0)`.
//!
//! Your mission: finish the flat, then build a podium that stands ON the floor.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/generate_custom_mesh.rs

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// A rectangle that stands on the floor (y = 0). The audience sits on the +Z side,
/// so they see it as drawn here:
///
/// ```text
///   3 ------- 2
///   |         |      y
///   |         |      |
///   0 ------- 1      +-- x
/// ```
fn painted_flat(width: f32, height: f32) -> Mesh {
    let (left, right) = (-width / 2.0, width / 2.0);
    let positions = vec![
        [left, 0.0, 0.0],
        [right, 0.0, 0.0],
        [right, height, 0.0],
        [left, height, 0.0],
    ];
    // Texture coordinates. Mind that v = 0 is the TOP of the picture.
    let uvs = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        // TODO: this is one triangle, and it faces backstage. Cover the whole
        // rectangle, facing the audience, using only the four corners above.
        .with_inserted_indices(Indices::U32(vec![0, 2, 1]))
    // TODO: the mesh has no normals yet.
}

/// A solid block of the given size. Its bottom is at y = 0, and it is centred in
/// x and z.
fn podium(size: Vec3) -> Mesh {
    // TODO: use the `Cuboid` primitive. It is centred on the origin, so half of it
    // would be under the floor. Move the mesh up. And mind the size!
    Mesh::from(Cuboid::default())
}

fn main() {
    for (name, mesh) in [("flat", painted_flat(4.0, 3.0)), ("podium", podium(Vec3::ONE))] {
        let triangles = mesh.triangles().unwrap().count();
        println!("{name}: {} vertices, {triangles} triangles", mesh.count_vertices());
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::primitives::MeshAabb;
    use bevy::mesh::VertexAttributeValues;

    /// The corners of all triangles in the mesh.
    fn triangles(mesh: &Mesh) -> Vec<[Vec3; 3]> {
        let triangles = mesh.triangles().expect("the mesh should be a list of whole triangles");
        triangles.map(|t| t.vertices).collect()
    }

    /// Points to the side from which the corners run counter-clockwise. Its length
    /// is twice the area.
    fn facing([a, b, c]: [Vec3; 3]) -> Vec3 {
        (b - a).cross(c - a)
    }

    /// Is `p` (in the plane of the flat) inside the triangle?
    fn covers([a, b, c]: [Vec3; 3], p: Vec3) -> bool {
        let sides = [facing([a, b, p]).z, facing([b, c, p]).z, facing([c, a, p]).z];
        sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0)
    }

    #[test]
    fn the_flat_faces_the_audience() {
        for triangle in triangles(&painted_flat(4.0, 3.0)) {
            assert!(
                facing(triangle).z > 0.0,
                "seen from the audience (+Z), the triangle {triangle:?} runs clockwise: \
                 they look at its invisible back"
            );
        }
    }

    #[test]
    fn the_flat_has_no_holes() {
        for (w, h) in [(4.0, 3.0), (1.0, 6.0)] {
            let mesh = painted_flat(w, h);
            let triangles = triangles(&mesh);
            for (x, y) in [(-0.4, 0.5), (0.4, 0.5), (0.0, 0.1), (0.0, 0.9)] {
                let spot = Vec3::new(x * w, y * h, 0.0);
                assert!(
                    triangles.iter().any(|t| covers(*t, spot)),
                    "there is a hole in the {w} x {h} flat at {spot}"
                );
            }
            let area: f32 = triangles.iter().map(|t| facing(*t).length() / 2.0).sum();
            assert!((area - w * h).abs() < 0.001, "the triangles overlap or stick out");
            let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            let (x, zero) = (w / 2.0, 0.0);
            assert_eq!(
                corners,
                [[-x, zero, zero], [x, zero, zero], [x, h, zero], [-x, h, zero]],
                "keep the vertices 0 to 3 of the drawing: the two triangles can share them"
            );
        }
    }

    #[test]
    fn the_flat_has_normals() {
        let mesh = painted_flat(4.0, 3.0);
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(VertexAttributeValues::as_float3)
            .expect("the flat has no normals, so no light can shade it");
        assert_eq!(normals.len(), 4, "every vertex needs one normal");
        let forward = |n: &[f32; 3]| Vec3::from(*n).distance(Vec3::Z) < 0.001;
        assert!(normals.iter().all(forward), "normals should point to +Z, not {normals:?}");
    }

    #[test]
    fn the_podium_stands_on_the_floor() {
        for size in [Vec3::new(2.0, 0.5, 1.0), Vec3::new(1.0, 3.0, 4.0)] {
            let mesh = podium(size);
            let bounds = mesh.get_aabb().expect("the podium has no vertices");
            let (min, max) = (Vec3::from(bounds.min()), Vec3::from(bounds.max()));
            assert!(
                (max - min).distance(size) < 0.001,
                "the podium should measure {size}, but it is {}",
                max - min
            );
            assert!(min.y.abs() < 0.001, "the podium's bottom should be at y = 0, not {}", min.y);
            assert!((min.x + max.x).abs() < 0.001 && (min.z + max.z).abs() < 0.001, "off centre");
            assert_eq!(triangles(&mesh).len(), 12, "a block has 6 sides of 2 triangles each");
        }
    }
}
