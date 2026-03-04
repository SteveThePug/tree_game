use crate::components::{ColorHandle, MeshHandle, Name, Position, Rotation, Scale};
use bevy::prelude::*;

#[derive(Component)]
pub struct Edge;

#[derive(Component)]
pub struct TreeNode;

#[derive(Bundle)]
pub struct TreeNodeBundle {
    pub node: TreeNode,
    pub name: Name,
    pub color: ColorHandle,
    pub shape: MeshHandle,
    pub position: Position,
    pub rotation: Rotation,
    pub scale: Scale,
}

impl TreeNodeBundle {
    pub fn new(
        position: Position,
        name: Name,
        shape: MeshHandle,
        color: ColorHandle,
        rotation: Rotation,
        scale: Scale,
    ) -> TreeNodeBundle {
        TreeNodeBundle {
            node: TreeNode,
            color,
            shape,
            position,
            name,
            rotation,
            scale,
        }
    }
}

#[derive(Bundle)]
pub struct EdgeBundle {
    pub edge: Edge,
    pub name: Name,
    pub color: ColorHandle,
    pub shape: MeshHandle,
    pub scale: Scale,
}

impl EdgeBundle {
    pub fn new(name: Name, shape: MeshHandle, color: ColorHandle, scale: Scale) -> EdgeBundle {
        EdgeBundle {
            edge: Edge,
            name,
            color,
            shape,
            scale,
        }
    }
}
