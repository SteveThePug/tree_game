use bevy::prelude::*;

use crate::components::{ColorHandle, MeshHandle, Name, Position, Rotation, Scale};
use crate::draw::DrawPlugin;
use crate::material::{MaterialHandles, MaterialPlugin};
use crate::mesh::{MeshHandles, MeshPlugin};

use crate::node::TreeNodeBundle;

mod components;
mod draw;
mod material;
mod mesh;
mod node;

/* The bevy App
 *
 * The app stores three fields:
 * 1. World     - Stores game data
 * 2. Schedule  - Holds systems that operate on this data
 * 3. Runner    - Interprets schedule to control execution strategy
 */

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.1)))
        .add_plugins((DefaultPlugins, DrawPlugin, MeshPlugin, MaterialPlugin))
        .add_systems(PostStartup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    material_handles: Res<MaterialHandles>,
    mesh_handles: Res<MeshHandles>,
) {
    let pos = Position(Vec3::new(0.0, 0.0, 0.0));
    let scale = Scale(Vec3::new(20.0, 20.0, 20.0));
    let rotation = Rotation(Quat::from_euler(EulerRot::ZYX, 0.0, 0.0, 0.0));
    let name = Name(String::from("Hello world"));
    let mat = ColorHandle(material_handles.color_material_handles[0].clone());
    let msh = MeshHandle(mesh_handles.shapes[1].clone());

    commands.spawn(TreeNodeBundle::new(pos, name, msh, mat, rotation, scale));
    commands.spawn(Camera2d);
}
