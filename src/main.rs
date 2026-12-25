//! `XrProjection::get_frustum_corners` mirrors the corners when it is asked with negative distances, which is how
//! Bevy asks. Bevy fits the sun's shadow cascades to those corners, so an eye that sees further to one side than to
//! the other has no sun shadow in part of its view.
//!
//! No headset is needed: this draws one such eye to a picture, with the projection as it is and with the corners
//! put right. The wall that fills the view is wholly in the shadow of a plate behind the camera.

use bevy::{
    app::ScheduleRunnerPlugin,
    camera::{CameraProjection, RenderTarget, SubCameraView},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    math::Vec3A,
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::ExitCondition,
};
use bevy_mod_xr::camera::{Fov, XrProjection, calculate_projection};
use std::time::Duration;

/// Where the wall is, just inside the distance that shadows reach.
const WALL_M: f32 = 19.0;
const SHADOWS_M: f32 = 20.0;

/// Behind the wall, so it is seen only if the wall was not drawn.
const NOTHING_DRAWN: Color = Color::srgb(0.0, 0.0, 1.0);

/// A left eye: it sees further out than towards the nose, and further down than up.
fn eye() -> Fov {
    Fov {
        angle_left: -54f32.to_radians(),
        angle_right: 40f32.to_radians(),
        angle_down: -55f32.to_radians(),
        angle_up: 44f32.to_radians(),
    }
}

/// The same projection with the corners where the eye really sees them.
#[derive(Clone, Debug)]
struct Unmirrored(XrProjection);

impl CameraProjection for Unmirrored {
    fn get_clip_from_view(&self) -> Mat4 {
        self.0.get_clip_from_view()
    }
    fn get_clip_from_view_for_sub(&self, sub: &SubCameraView) -> Mat4 {
        self.0.get_clip_from_view_for_sub(sub)
    }
    fn update(&mut self, width: f32, height: f32) {
        self.0.update(width, height);
    }
    fn far(&self) -> f32 {
        self.0.far()
    }
    fn get_frustum_corners(&self, z_near: f32, z_far: f32) -> [Vec3A; 8] {
        expected(z_near, z_far)
    }
}

/// Bottom right, top right, top left, bottom left, near and then far, as Bevy's `PerspectiveProjection` gives them.
fn expected(z_near: f32, z_far: f32) -> [Vec3A; 8] {
    let Fov { angle_left, angle_right, angle_down, angle_up } = eye();
    let (l, r, d, u) = (angle_left.tan(), angle_right.tan(), angle_down.tan(), angle_up.tan());
    let at = |x: f32, y: f32, z: f32| Vec3A::new(x * z.abs(), y * z.abs(), z);
    [
        at(r, d, z_near), at(r, u, z_near), at(l, u, z_near), at(l, d, z_near),
        at(r, d, z_far), at(r, u, z_far), at(l, u, z_far), at(l, d, z_far),
    ]
}

fn main() {
    let xr = XrProjection { near: 0.1, projection_matrix: calculate_projection(0.1, eye()) };

    println!("get_frustum_corners(-0.5, -10.0), the far four, and where the projection itself draws them (x, y from -1 to 1):");
    let ndc = |p: Vec3A| xr.get_clip_from_view().project_point3(p.into());
    for (i, name) in ["bottom right", "top right", "top left", "bottom left"].into_iter().enumerate() {
        let (got, want) = (xr.get_frustum_corners(-0.5, -10.0)[4 + i], expected(-0.5, -10.0)[4 + i]);
        println!("  {name:12}  gives {got:.2}, drawn at {:.2}   should be {want:.2}, drawn at {:.2}", ndc(got).truncate(), ndc(want).truncate());
    }

    draw("xr_projection.png", Projection::custom(xr.clone()));
    draw("corners_put_right.png", Projection::custom(Unmirrored(xr)));
}

#[derive(Resource)]
struct Picture(Handle<Image>, &'static str);

fn draw(file: &'static str, projection: Projection) {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() }).disable::<bevy::log::LogPlugin>()
            // Otherwise the picture can be taken before the shaders are ready, with nothing in it.
            .set(RenderPlugin { synchronous_pipeline_compilation: true, ..default() }))
        .insert_resource(ClearColor(NOTHING_DRAWN))
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_millis(16)))
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .add_systems(Startup, move |mut commands: Commands, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>| {
            let mut image = Image::new_target_texture(640, 692, TextureFormat::Rgba8UnormSrgb, None);
            image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            let picture = images.add(image);
            commands.insert_resource(Picture(picture.clone(), file));
            commands.spawn((Camera3d::default(), bevy::core_pipeline::tonemapping::Tonemapping::None, Msaa::Off, projection.clone(), RenderTarget::Image(picture.into())));

            let white = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 1.0, ..default() });
            commands.spawn((Mesh3d(meshes.add(Cuboid::new(200.0, 200.0, 0.2))), MeshMaterial3d(white.clone()), Transform::from_xyz(0.0, 0.0, -WALL_M)));

            // The sun is behind the camera, high and to one side, and the plate stands in front of all of it.
            let sun = Transform::from_xyz(3.0, 4.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y);
            commands.spawn((Mesh3d(meshes.add(Cuboid::new(400.0, 400.0, 0.2))), MeshMaterial3d(white), Transform { translation: sun.back() * 15.0, ..sun }));
            commands.spawn((
                DirectionalLight { shadow_maps_enabled: true, ..default() },
                CascadeShadowConfigBuilder { num_cascades: 3, maximum_distance: SHADOWS_M, first_cascade_far_bound: 3.0, ..default() }.build(),
                sun,
            ));
        })
        .add_systems(Update, |mut commands: Commands, picture: Res<Picture>, mut frame: Local<u32>| {
            *frame += 1;
            if *frame == 60 {
                commands.spawn(Screenshot::image(picture.0.clone())).observe(save);
            }
        })
        .run();
}

fn save(shot: On<ScreenshotCaptured>, picture: Res<Picture>, mut exit: MessageWriter<AppExit>) {
    let image = shot.image.clone().try_into_dynamic().unwrap().to_rgb8();
    assert!(image.pixels().all(|p| p.0 != [0, 0, 255]), "the wall was not drawn");
    let lit = image.pixels().filter(|p| p.0[0] > 128).count();
    println!("{}: {:.2}% of the wall is lit; all of it is in shadow", picture.1, 100.0 * lit as f32 / (image.width() * image.height()) as f32);
    image.save(picture.1).unwrap();
    exit.write(AppExit::Success);
}
