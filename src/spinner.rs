//! Placeholder feature: a spinning, flat-shaded icosphere. Shows the
//! module/plugin/test layout.

use bevy::prelude::*;

pub struct SpinnerPlugin;

impl Plugin for SpinnerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, spin);
    }
}

/// Rotates the entity around Y. `Reflect` makes it visible and editable over BRP.
#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
pub struct Spin {
    /// Radians per second.
    pub speed: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 1.5, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3.0, 6.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Duplicated vertices with face normals give the faceted low-poly look.
    let mut mesh = Sphere::new(1.0).mesh().ico(1).expect("valid subdivisions");
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    commands.spawn((
        Name::new("Spinner"),
        Spin { speed: 0.6 },
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.15, 0.15),
            perceptual_roughness: 0.9,
            ..default()
        })),
    ));
}

fn spin(time: Res<Time>, mut query: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut query {
        transform.rotate_y(spin.speed * time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn y_angle(app: &App, entity: Entity) -> f32 {
        let transform = app.world().get::<Transform>(entity).unwrap();
        transform.rotation.to_euler(EulerRot::YXZ).0
    }

    /// Headless test pattern: MinimalPlugins (no window/GPU), manual time steps.
    #[test]
    fn spin_rotates_by_speed_times_delta() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )))
            .add_systems(Update, spin);
        let entity = app
            .world_mut()
            .spawn((Spin { speed: 2.0 }, Transform::default()))
            .id();

        app.update();
        let before = y_angle(&app, entity);
        app.update();
        let after = y_angle(&app, entity);

        assert!(
            (after - before - 0.5).abs() < 1e-4,
            "rotated {}",
            after - before
        );
    }
}
