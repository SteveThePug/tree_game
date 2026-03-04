use crate::components::{ColorHandle, MeshHandle, Position, Rotation, Scale};
use bevy::prelude::*;

pub struct DrawPlugin;
impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw);
    }
}

pub fn draw(
    mut commands: Commands,
    parents: Query<(
        Entity,
        &MeshHandle,
        &ColorHandle,
        &Position,
        &Scale,
        &Rotation,
    )>,
) {
    for (_, shape, color, position, scale, rotation) in parents {
        commands.spawn((
            Mesh2d(shape.0.clone()),
            MeshMaterial2d(color.0.clone()),
            Transform {
                translation: position.0,
                rotation: rotation.0,
                scale: scale.0,
            },
        ));
    }
}
