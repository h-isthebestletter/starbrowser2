use notan::prelude::*;
// use notan::math;
use notan::math::{
    Quat, Vec3, Mat4
};

// mod data_structs;
mod sql;

const STAR_VERT: ShaderSource = notan::include_vertex_shader!("src/star_vertex.glsl");
const STAR_FRAG: ShaderSource = notan::include_fragment_shader!("src/star_fragment.glsl");
const LINE_VERT: ShaderSource = notan::include_vertex_shader!("src/line_vertex.glsl");
const LINE_FRAG: ShaderSource = notan::include_fragment_shader!("src/line_fragment.glsl");

#[derive(AppState)]
struct State {
    vertical_fov: f32,
    star_translation: Vec3,
    player_quaternion: Quat,
    mouse_captured: bool,
    slow_mode: bool,
    draw_lines: bool,
    fullscreen: bool,
    star_size_factor: f32,

    // rendering stuff
    window_size: (u32, u32),
    clear_options: ClearOptions,
    // for stars
    star_pipeline: Pipeline,
    star_instances_vbo: Buffer,
    star_quad_vbo: Buffer,
    star_count: i32,
    star_texture: Texture,
    // for lines
    line_pipeline: Pipeline,
    line_vbo: Buffer,
    line_count: i32,
}

#[uniform]
struct Uniforms {
    star_translation: Vec3,
    star_size_factor: f32,
    view_matrix: Mat4,
    proj_matrix: Mat4,
    proj_matrix_2d: Mat4,
}

fn setup(gfx: &mut Graphics) -> State {
    let star_translation = Vec3::ZERO;
    let player_quaternion = Quat::IDENTITY;
    let vertical_fov = 1.0;
    
    let clear_options = ClearOptions::color(Color::BLACK);

    // star instances
    let star_instance_info = VertexInfo::new()
        .attr(1, VertexFormat::Float32x3)
        .attr(2, VertexFormat::Float32)
        .attr(3, VertexFormat::Float32)
        .step_mode(VertexStepMode::Instance);

    // star instances vbo
    let star_instances = sql::query_star_data().expect("Failed to get star data");

    let star_instances_vbo = gfx
        .create_vertex_buffer()
        .with_info(&star_instance_info)
        .with_data(&star_instances)
        .build()
        .unwrap();

    // star quad vbo
    let star_quad_vertex_info = VertexInfo::new()
        .attr(0, VertexFormat::Float32x2);
    
    let star_quad = [
        -0.5, -0.5,
        0.5, -0.5,
        -0.5, 0.5,
        0.5, 0.5,
    ];

    let star_quad_vbo = gfx
        .create_vertex_buffer()
        .with_info(&star_quad_vertex_info)
        .with_data(&star_quad)
        .build()
        .unwrap();

    // star texture
    let star_texture = gfx
        .create_texture()
        .from_image(include_bytes!("assets/star.png"))
        .build()
        .unwrap();

    let star_pipeline = gfx.create_pipeline()
        .from(&STAR_VERT, &STAR_FRAG)
        .with_vertex_info(&star_quad_vertex_info)
        .with_vertex_info(&star_instance_info)
        .with_texture_location(0, "starTexture")
        // .with_color_blend(BlendMode::ADD)
        .with_alpha_blend(BlendMode::ADD)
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
        mouse_captured: true,
        slow_mode: false,
        draw_lines: true,
        fullscreen: false,
        star_size_factor: 0.1,
        // rendering stuff
        window_size: (1, 1),
        clear_options,
        // stars
        star_pipeline,
        star_instances_vbo,
        star_quad_vbo,
        star_count: star_instances.len() as i32 / 5, // one star is f32x5
        star_texture,
        // lines
        line_pipeline,
        line_vbo,
        line_count: line_vertices.len() as i32 / 3, // one line is f32x3
    }
}

fn draw(gfx: &mut Graphics, state: &mut State) {
    let mut renderer = gfx.create_renderer();
    let uniforms = gfx.create_uniform_buffer(2, "Uniforms")
        .with_data(&Uniforms {
            star_translation: state.star_translation,
            star_size_factor: state.star_size_factor,
            view_matrix: Mat4::from_quat(state.player_quaternion) * Mat4::from_translation(state.star_translation),
            proj_matrix: Mat4::perspective_rh_gl(state.vertical_fov, state.window_size.0 as f32 / state.window_size.1 as f32, 0.001, 100000.0),
            proj_matrix_2d: Mat4::orthographic_rh_gl(0.0, state.window_size.0 as f32, state.window_size.1 as f32, 0.0, -1.0, 1.0),
        })
        .build()
        .unwrap();

    renderer.begin(Some(state.clear_options));
    {
        // stars
        renderer.set_primitive(DrawPrimitive::TriangleStrip);
        renderer.set_pipeline(&state.star_pipeline);
        renderer.bind_texture(0, &state.star_texture);
        renderer.bind_buffers(&[&state.star_quad_vbo, &state.star_instances_vbo, &uniforms]);
        renderer.draw_instanced(0, 4, state.star_count);
        // lines
        if state.draw_lines {
            renderer.set_primitive(DrawPrimitive::Lines);
            renderer.set_pipeline(&state.line_pipeline);
            renderer.bind_buffers(&[&state.line_vbo, &uniforms]);
            renderer.draw(0, state.line_count);
        }
    }
    renderer.end();

    gfx.render(&renderer);
}

fn update(app: &mut App, state: &mut State) {
    let backend: &mut dyn notan::app::Backend = app.backend::<notan::backend::DefaultBackend>().unwrap();
    state.window_size = backend.window().size();

    // lock/unlock mouse
    backend.window().set_capture_cursor(state.mouse_captured);
    state.mouse_captured = !app.keyboard.is_down(KeyCode::LAlt);
    if state.mouse_captured {
        app.window().set_cursor(CursorIcon::None);
    } else {
        app.window().set_cursor(CursorIcon::Default);
    }

    // fullscreen
    if app.keyboard.was_released(KeyCode::F11) {
        state.fullscreen = !state.fullscreen;
        app.window().set_fullscreen(state.fullscreen);
    }
    
    // zoom
    if app.keyboard.is_down(KeyCode::Comma) {
        state.vertical_fov *= 1.024;
        state.vertical_fov = state.vertical_fov.min(std::f32::consts::PI);
    }
    if app.keyboard.is_down(KeyCode::Period) {
        state.vertical_fov *= 0.9765625;
    }
    if app.keyboard.is_down(KeyCode::RBracket) {
        state.star_size_factor *= 1.024;
    }
    if app.keyboard.is_down(KeyCode::LBracket) {
        state.star_size_factor *= 0.9765625;
    }

    // move around slower (slow mode)
    state.slow_mode = app.keyboard.is_down(KeyCode::LShift);
    let speed_multiplier = if state.slow_mode { 0.01 } else { 1.0 };

    // draw lines
    if app.keyboard.was_released(KeyCode::Slash) {
        state.draw_lines = !state.draw_lines;
    }

    // movement transformations
    let conj_quat = state.player_quaternion.conjugate();
    // we're moving the stars, not the camera
    if app.keyboard.is_down(KeyCode::W) {
        state.star_translation += conj_quat.mul_vec3(Vec3::Z * speed_multiplier);
    }
    if app.keyboard.is_down(KeyCode::S) {
        state.star_translation -= conj_quat.mul_vec3(Vec3::Z * speed_multiplier);
    }
    if app.keyboard.is_down(KeyCode::A) {
        state.star_translation += conj_quat.mul_vec3(Vec3::X * speed_multiplier);
    }
    if app.keyboard.is_down(KeyCode::D) {
        state.star_translation -= conj_quat.mul_vec3(Vec3::X * speed_multiplier);
    }
    if app.keyboard.is_down(KeyCode::E) {
        state.star_translation += conj_quat.mul_vec3(Vec3::Y * speed_multiplier);
    }
    if app.keyboard.is_down(KeyCode::Q) {
        state.star_translation -= conj_quat.mul_vec3(Vec3::Y * speed_multiplier);
    }
    if app.keyboard.was_pressed(KeyCode::Home) {
        state.star_translation = Vec3::ZERO;
    }

    // rotation transformations
    let x_axis = conj_quat.mul_vec3(Vec3::X);
    let y_axis = conj_quat.mul_vec3(Vec3::Y);
    let z_axis = conj_quat.mul_vec3(Vec3::Z);

    let angle = 0.005 * state.vertical_fov; // radians per frame
    let mut transform_queue = vec![];

    if state.mouse_captured {
        // mouse-controlled camera rotation
        transform_queue.push(Quat::from_axis_angle(x_axis, angle * app.mouse.motion_delta.1 as f32));
        transform_queue.push(Quat::from_axis_angle(y_axis, angle * app.mouse.motion_delta.0 as f32));

        // keyboard-controlled camera rotation
        // if app.keyboard.is_down(KeyCode::W) {
        //     transform_queue.push(Quat::from_axis_angle(x_axis, -angle));
        // }
        // if app.keyboard.is_down(KeyCode::S) {
        //     transform_queue.push(Quat::from_axis_angle(x_axis, angle));
        // }
        // if app.keyboard.is_down(KeyCode::A) {
        //     transform_queue.push(Quat::from_axis_angle(y_axis, -angle));
        // }
        // if app.keyboard.is_down(KeyCode::D) {
        //     transform_queue.push(Quat::from_axis_angle(y_axis, angle));
        // }
        if app.keyboard.is_down(KeyCode::X) {
            transform_queue.push(Quat::from_axis_angle(z_axis, -angle * 3.0));
        }
        if app.keyboard.is_down(KeyCode::Z) {
            transform_queue.push(Quat::from_axis_angle(z_axis, angle * 3.0));
        }

    }

    // applying transformations
    for transform in transform_queue {
        state.player_quaternion = state.player_quaternion.mul_quat(transform);
    }
    state.player_quaternion = state.player_quaternion.normalize();
}

#[notan_main]
fn main() -> Result<(), String> {
    notan::init_with(setup).add_plugin(notan_extra::FpsLimit::new(60)).add_config(WindowConfig {
        title: String::from("Notan star browser"),
        ..Default::default()
    }).update(update).draw(draw).build()
}
