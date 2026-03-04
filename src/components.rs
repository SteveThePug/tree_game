use bevy::prelude::*;

pub struct ComponentPlugin;

#[derive(Component)]
pub struct Position(pub Vec3);

#[derive(Component)]
pub struct Name(pub String);

#[derive(Component)]
pub struct Scale(pub Vec3);

#[derive(Component)]
pub struct Rotation(pub Quat);

#[derive(Clone, Component)]
pub struct ColorHandle(pub Handle<ColorMaterial>);

#[derive(Clone, Component)]
pub struct MeshHandle(pub Handle<Mesh>);
