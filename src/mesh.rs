use bevy::mesh::{CircleMeshBuilder, Segment2dMeshBuilder};
use bevy::prelude::*;

pub struct MeshPlugin;
impl Plugin for MeshPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_meshes);
    }
}

#[derive(Resource)]
pub struct MeshHandles {
    pub shapes: Vec<Handle<Mesh>>,
}

pub fn create_meshes(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let mut shape_mesh_handle = vec![];

    let line_handle = meshes.add(Segment2dMeshBuilder::new(Segment2d {
        vertices: [Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 1.0, y: 0.0 }],
    }));

    let circle_handle = meshes.add(CircleMeshBuilder::new(1.0, 20));

    shape_mesh_handle.push(line_handle);
    shape_mesh_handle.push(circle_handle);

    commands.insert_resource(MeshHandles {
        shapes: shape_mesh_handle,
    });
}
