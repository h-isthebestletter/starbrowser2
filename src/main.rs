use notan::prelude::*;
// use notan::math;
use notan::math::{
    Quat, Vec3, Mat4
};

mod data_structs;
mod sql;

const STAR_VERT: ShaderSource = notan::include_vertex_shader!("src/vertex.glsl");
const STAR_FRAG: ShaderSource = notan::include_fragment_shader!("src/fragment.glsl");
const LINE_VERT: ShaderSource = notan::include_vertex_shader!("src/line_vertex.glsl");
const LINE_FRAG: ShaderSource = notan::include_fragment_shader!("src/line_fragment.glsl");

#[derive(AppState)]
struct State {
    vertical_fov: f32,
    star_translation: Vec3,
    player_quaternion: Quat,

    // rendering stuff
    window_size: (u32, u32),
    clear_options: ClearOptions,
    // for stars
    star_pipeline: Pipeline,
    star_vbo: Buffer, // vertex buffer object
    star_count: i32,
    // for lines
    line_pipeline: Pipeline,
    line_vbo: Buffer,
    line_count: i32,
}

#[uniform]
struct Uniforms {
    star_translation: Vec3,
    view_matrix: Mat4,
    proj_matrix: Mat4,
}

fn setup(gfx: &mut Graphics) -> State {
    let star_translation = Vec3::ZERO;
    let player_quaternion = Quat::IDENTITY;
    let vertical_fov = 1.0;
    
    let clear_options = ClearOptions::color(Color::BLACK);

    // stars
    let star_vertex_info = VertexInfo::new()
        .attr(0, VertexFormat::Float32x3)
        .attr(1, VertexFormat::Float32)
        .attr(2, VertexFormat::Float32);

    let star_pipeline = gfx.create_pipeline()
        .from(&STAR_VERT, &STAR_FRAG)
        .with_vertex_info(&star_vertex_info)
        .with_srgb_space(false)
        .with_point_size_available(true)
        .build()
        .unwrap();

    let star_vertices = sql::query_star_data().expect("Failed to get star data");

    let star_vbo = gfx
        .create_vertex_buffer()
        .with_info(&star_vertex_info)
        .with_data(&star_vertices)
        .build()
        .unwrap();

    // lines
    let line_vertex_info = VertexInfo::new().attr(0, VertexFormat::Float32x3);

    let line_pipeline = gfx.create_pipeline()
        .from(&LINE_VERT, &LINE_FRAG)
        .with_vertex_info(&line_vertex_info)
        .build()
        .unwrap();

    let line_vertices = sql::query_line_data().expect("Failed to get line data");

    let line_vbo = gfx
        .create_vertex_buffer()
        .with_info(&line_vertex_info)
        .with_data(&line_vertices)
        .build()
        .unwrap();

    State {
        vertical_fov,
        star_translation,
        player_quaternion,
        // rendering stuff
        window_size: (1, 1),
        clear_options,
        star_pipeline,
        star_vbo,
        star_count: star_vertices.len() as i32,
        line_pipeline,
        line_vbo,
        line_count: line_vertices.len() as i32,
    }
}

fn draw(gfx: &mut Graphics, state: &mut State) {
    let mut renderer = gfx.create_renderer();
    let uniforms = gfx.create_uniform_buffer(1, "Uniforms")
        .with_data(&Uniforms {
            star_translation: state.star_translation,
            view_matrix: Mat4::from_quat(state.player_quaternion) * Mat4::from_translation(state.star_translation),
            proj_matrix: Mat4::perspective_rh_gl(state.vertical_fov, state.window_size.0 as f32 / state.window_size.1 as f32, 0.001, 100000.0),
        })
        .build()
        .unwrap();

    renderer.begin(Some(state.clear_options));
    {
        // stars
        renderer.set_primitive(DrawPrimitive::Points);
        renderer.set_pipeline(&state.star_pipeline);
        renderer.bind_buffers(&[&state.star_vbo, &uniforms]);
        renderer.draw(0, state.star_count / 5); // each star is f32x5
        // lines
        renderer.set_primitive(DrawPrimitive::Lines);
        renderer.set_pipeline(&state.line_pipeline);
        renderer.bind_buffers(&[&state.line_vbo, &uniforms]);
        renderer.draw(0, state.line_count / 3); // each line is f32x5
    }
    renderer.end();

    gfx.render(&renderer);
}

fn update(app: &mut App, state: &mut State) {
    state.window_size = app.backend.window().size();
    let conj_quat = state.player_quaternion.conjugate();

    if app.keyboard.is_down(KeyCode::Comma) {
        state.vertical_fov *= 1.024;
        state.vertical_fov = state.vertical_fov.min(std::f32::consts::PI);
    }

    if app.keyboard.is_down(KeyCode::Period) {
        state.vertical_fov *= 0.9765625;
    }

    // we're moving the stars, not the camera
    if app.keyboard.is_down(KeyCode::Up) {
        state.star_translation += conj_quat.mul_vec3(Vec3::Z);
    }
    if app.keyboard.is_down(KeyCode::Down) {
        state.star_translation -= conj_quat.mul_vec3(Vec3::Z);
    }
    if app.keyboard.is_down(KeyCode::Left) {
        state.star_translation += conj_quat.mul_vec3(Vec3::X);
    }
    if app.keyboard.is_down(KeyCode::Right) {
        state.star_translation -= conj_quat.mul_vec3(Vec3::X);
    }
    if app.keyboard.is_down(KeyCode::PageDown) {
        state.star_translation += conj_quat.mul_vec3(Vec3::Y);
    }
    if app.keyboard.is_down(KeyCode::PageUp) {
        state.star_translation -= conj_quat.mul_vec3(Vec3::Y);
    }
    if app.keyboard.was_pressed(KeyCode::Home) {
        state.star_translation = Vec3::ZERO;
    }

    let x_axis = conj_quat.mul_vec3(Vec3::X);
    let y_axis = conj_quat.mul_vec3(Vec3::Y);
    let z_axis = conj_quat.mul_vec3(Vec3::Z);

    let angle = 0.01 * state.vertical_fov; // radians per frame
    let mut transform_queue = vec![];

    if app.keyboard.is_down(KeyCode::W) {
        transform_queue.push(Quat::from_axis_angle(x_axis, -angle));
    }
    if app.keyboard.is_down(KeyCode::S) {
        transform_queue.push(Quat::from_axis_angle(x_axis, angle));
    }
    if app.keyboard.is_down(KeyCode::A) {
        transform_queue.push(Quat::from_axis_angle(y_axis, -angle));
    }
    if app.keyboard.is_down(KeyCode::D) {
        transform_queue.push(Quat::from_axis_angle(y_axis, angle));
    }
    if app.keyboard.is_down(KeyCode::E) {
        transform_queue.push(Quat::from_axis_angle(z_axis, -angle * 2.0));
    }
    if app.keyboard.is_down(KeyCode::Q) {
        transform_queue.push(Quat::from_axis_angle(z_axis, angle * 2.0));
    }

    for transform in transform_queue {
        state.player_quaternion = state.player_quaternion.mul_quat(transform);
    }

    std::thread::sleep(std::time::Duration::from_micros(167));
}

#[notan_main]
fn main() -> Result<(), String> {
    notan::init_with(setup).add_plugin(notan::extra::FpsLimit::new(60)).update(update).draw(draw).build()
}
