use portfolio_core::{hex_to_rgb, light_rays_anchor_and_dir};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, MouseEvent, WebGlProgram, WebGlRenderingContext as GL, WebGlShader,
    WebGlUniformLocation,
};

const VERTEX_SHADER: &str = r#"
attribute vec2 position;
varying vec2 vUv;
void main() {
  vUv = position * 0.5 + 0.5;
  gl_Position = vec4(position, 0.0, 1.0);
}
"#;

const FRAGMENT_SHADER: &str = r#"
precision highp float;

uniform float iTime;
uniform vec2  iResolution;

uniform vec2  rayPos;
uniform vec2  rayDir;
uniform vec3  raysColor;
uniform float raysSpeed;
uniform float lightSpread;
uniform float rayLength;
uniform float pulsating;
uniform float fadeDistance;
uniform float saturation;
uniform vec2  mousePos;
uniform float mouseInfluence;
uniform float noiseAmount;
uniform float distortion;
uniform float intensity;

varying vec2 vUv;

float noise(vec2 st) {
  return fract(sin(dot(st.xy, vec2(12.9898,78.233))) * 43758.5453123);
}

float rayStrength(vec2 raySource, vec2 rayRefDirection, vec2 coord,
                  float seedA, float seedB, float speed) {
  vec2 sourceToCoord = coord - raySource;
  vec2 dirNorm = normalize(sourceToCoord);
  float cosAngle = dot(dirNorm, rayRefDirection);

  float distortedAngle = cosAngle + distortion * sin(iTime * 2.0 + length(sourceToCoord) * 0.01) * 0.2;
  float spreadFactor = pow(max(distortedAngle, 0.0), 1.0 / max(lightSpread, 0.001));

  float distance = length(sourceToCoord);
  float screenSize = max(iResolution.x, iResolution.y);
  float maxDistance = screenSize * rayLength;
  float lengthFalloff = clamp((maxDistance - distance) / maxDistance, 0.0, 1.0);

  float fadeFalloff = clamp((screenSize * fadeDistance - distance) / (screenSize * fadeDistance), 0.5, 1.0);
  float pulse = pulsating > 0.5 ? (0.8 + 0.2 * sin(iTime * speed * 3.0)) : 1.0;

  float baseStrength = clamp(
    (0.45 + 0.15 * sin(distortedAngle * seedA + iTime * speed)) +
    (0.3 + 0.2 * cos(-distortedAngle * seedB + iTime * speed)),
    0.0, 1.0
  );

  return baseStrength * lengthFalloff * fadeFalloff * spreadFactor * pulse;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
  vec2 coord = vec2(fragCoord.x, iResolution.y - fragCoord.y);

  vec2 finalRayDir = rayDir;
  if (mouseInfluence > 0.0) {
    vec2 mouseScreenPos = mousePos * iResolution.xy;
    vec2 mouseDirection = normalize(mouseScreenPos - rayPos);
    finalRayDir = normalize(mix(rayDir, mouseDirection, mouseInfluence));
  }

  vec4 rays1 = vec4(1.0) * rayStrength(rayPos, finalRayDir, coord, 36.2214, 21.11349, 1.5 * raysSpeed);
  vec4 rays2 = vec4(1.0) * rayStrength(rayPos, finalRayDir, coord, 22.3991, 18.0234, 1.1 * raysSpeed);

  fragColor = rays1 * 0.5 + rays2 * 0.4;

  if (noiseAmount > 0.0) {
    float n = noise(coord * 0.01 + iTime * 0.1);
    fragColor.rgb *= (1.0 - noiseAmount + noiseAmount * n);
  }

  float brightness = 1.0 - (coord.y / iResolution.y);
  fragColor.x *= 0.1 + brightness * 0.8;
  fragColor.y *= 0.3 + brightness * 0.6;
  fragColor.z *= 0.5 + brightness * 0.5;

  if (saturation != 1.0) {
    float gray = dot(fragColor.rgb, vec3(0.299, 0.587, 0.114));
    fragColor.rgb = mix(vec3(gray), fragColor.rgb, saturation);
  }

  fragColor.rgb *= raysColor;
  fragColor.rgb *= intensity;
}

void main() {
  vec4 color;
  mainImage(color, gl_FragCoord.xy);
  gl_FragColor = color;
}
"#;

struct RayState {
    gl: GL,
    canvas: HtmlCanvasElement,
    container: HtmlElement,
    u_time: Option<WebGlUniformLocation>,
    u_res: Option<WebGlUniformLocation>,
    u_ray_pos: Option<WebGlUniformLocation>,
    u_ray_dir: Option<WebGlUniformLocation>,
    u_mouse_pos: Option<WebGlUniformLocation>,
    u_intensity: Option<WebGlUniformLocation>,
    mouse: [f32; 2],
    smooth_mouse: [f32; 2],
    visible: bool,
    width: f32,
    height: f32,
    rect_doc: (f64, f64, f64, f64),
}

pub fn init() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(container_el) = document.get_element_by_id("light-rays-container") else {
        return;
    };
    let Ok(container) = container_el.dyn_into::<HtmlElement>() else {
        return;
    };
    let Ok(canvas_el) = document.create_element("canvas") else {
        return;
    };
    let Ok(canvas) = canvas_el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    let _ = canvas.style().set_property("width", "100%");
    let _ = canvas.style().set_property("height", "100%");
    let _ = container.append_child(&canvas);

    // Match the existing OGL renderer's compositing and antialias settings.
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"premultipliedAlpha".into(), &false.into());
    let _ = js_sys::Reflect::set(&options, &"antialias".into(), &false.into());
    let Ok(Some(ctx)) = canvas.get_context_with_context_options("webgl", &options) else {
        return;
    };
    let Ok(gl) = ctx.dyn_into::<GL>() else {
        return;
    };

    let Some(program) = link_program(&gl, VERTEX_SHADER, FRAGMENT_SHADER) else {
        return;
    };
    gl.use_program(Some(&program));

    let vertices: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];
    let Some(buffer) = gl.create_buffer() else {
        return;
    };
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(&buffer));
    unsafe {
        let view = js_sys::Float32Array::view(&vertices);
        gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::STATIC_DRAW);
    }
    let pos_loc = gl.get_attrib_location(&program, "position");
    if pos_loc >= 0 {
        gl.enable_vertex_attrib_array(pos_loc as u32);
        gl.vertex_attrib_pointer_with_i32(pos_loc as u32, 2, GL::FLOAT, false, 0, 0);
    }

    let color = hex_to_rgb("#ffffff");
    let is_mobile = window
        .match_media("(min-width: 768px)")
        .ok()
        .flatten()
        .map(|mq| !mq.matches())
        .unwrap_or(false);
    let intensity = if is_mobile { 2.5 } else { 1.0 };

    set_uniform_3f(&gl, &program, "raysColor", color[0], color[1], color[2]);
    set_uniform_1f(&gl, &program, "raysSpeed", 1.5);
    set_uniform_1f(&gl, &program, "lightSpread", 0.9);
    set_uniform_1f(&gl, &program, "rayLength", 3.0);
    set_uniform_1f(&gl, &program, "pulsating", 0.0);
    set_uniform_1f(&gl, &program, "fadeDistance", 1.0);
    set_uniform_1f(&gl, &program, "saturation", 1.9);
    set_uniform_1f(&gl, &program, "mouseInfluence", 0.3);
    set_uniform_1f(&gl, &program, "noiseAmount", 0.0);
    set_uniform_1f(&gl, &program, "distortion", 0.0);
    set_uniform_1f(&gl, &program, "intensity", intensity);

    gl.clear_color(0.0, 0.0, 0.0, 0.0);

    let state = Rc::new(RefCell::new(RayState {
        u_time: gl.get_uniform_location(&program, "iTime"),
        u_res: gl.get_uniform_location(&program, "iResolution"),
        u_ray_pos: gl.get_uniform_location(&program, "rayPos"),
        u_ray_dir: gl.get_uniform_location(&program, "rayDir"),
        u_mouse_pos: gl.get_uniform_location(&program, "mousePos"),
        u_intensity: gl.get_uniform_location(&program, "intensity"),
        gl,
        canvas,
        container: container.clone(),
        mouse: [0.5, 0.5],
        smooth_mouse: [0.5, 0.5],
        visible: true,
        width: 1.0,
        height: 1.0,
        rect_doc: (0.0, 0.0, 1.0, 1.0),
    }));

    resize_canvas(&mut state.borrow_mut());

    // Resize listener
    let state_resize = Rc::clone(&state);
    let on_resize = Closure::<dyn FnMut()>::new(move || {
        let mut s = state_resize.borrow_mut();
        resize_canvas(&mut s);
        if let Some(win) = web_sys::window() {
            let mobile = win
                .match_media("(min-width: 768px)")
                .ok()
                .flatten()
                .map(|mq| !mq.matches())
                .unwrap_or(false);
            s.gl.uniform1f(s.u_intensity.as_ref(), if mobile { 2.5 } else { 1.0 });
        }
    });
    let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    on_resize.forget();

    // Mouse listener (uses cached document-relative rect to avoid per-move layout reflow)
    let state_mouse = Rc::clone(&state);
    let on_mouse = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
        let mut s = state_mouse.borrow_mut();
        if !s.visible || s.rect_doc.2 <= 0.0 || s.rect_doc.3 <= 0.0 {
            return;
        }
        let (sx, sy) = crate::current_scroll();
        let x = ((e.client_x() as f64 + sx - s.rect_doc.0) / s.rect_doc.2) as f32;
        let y = ((e.client_y() as f64 + sy - s.rect_doc.1) / s.rect_doc.3) as f32;
        s.mouse = [x, y];
    });
    let _ = window.add_event_listener_with_callback("mousemove", on_mouse.as_ref().unchecked_ref());
    on_mouse.forget();

    // IntersectionObserver to pause rendering when scrolled away
    let state_obs = Rc::clone(&state);
    let obs_cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        let raw = entries.get(0);
        if let Some(entry) = raw.dyn_ref::<IntersectionObserverEntry>() {
            state_obs.borrow_mut().visible = entry.is_intersecting();
        }
    });
    let opts = IntersectionObserverInit::new();
    opts.set_threshold(&JsValue::from_f64(0.05));
    if let Ok(observer) =
        IntersectionObserver::new_with_options(obs_cb.as_ref().unchecked_ref(), &opts)
    {
        observer.observe(&container);
        std::mem::forget(observer);
    }
    obs_cb.forget();

    let state_raf = Rc::clone(&state);
    let reduced_motion = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten();
    crate::start_raf_loop(move |t| {
        let mut s = state_raf.borrow_mut();
        if s.visible {
            let reduce = reduced_motion.as_ref().is_some_and(|media| media.matches());
            if reduce {
                s.smooth_mouse = [0.5, 0.5];
            } else {
                s.smooth_mouse[0] = s.smooth_mouse[0] * 0.92 + s.mouse[0] * 0.08;
                s.smooth_mouse[1] = s.smooth_mouse[1] * 0.92 + s.mouse[1] * 0.08;
            }

            s.gl.uniform1f(
                s.u_time.as_ref(),
                if reduce { 0.0 } else { (t * 0.001) as f32 },
            );
            s.gl.uniform2f(s.u_mouse_pos.as_ref(), s.smooth_mouse[0], s.smooth_mouse[1]);
            s.gl.draw_arrays(GL::TRIANGLES, 0, 3);
        }
    });
}

fn resize_canvas(s: &mut RayState) {
    let dpr = web_sys::window()
        .map(|w| w.device_pixel_ratio().min(2.0))
        .unwrap_or(1.0);
    let (sx, sy) = crate::current_scroll();
    let r = s.container.get_bounding_client_rect();
    s.rect_doc = (r.left() + sx, r.top() + sy, r.width(), r.height());
    let w_css = r.width().max(1.0);
    let h_css = r.height().max(1.0);
    let w = (w_css * dpr).round().max(1.0) as u32;
    let h = (h_css * dpr).round().max(1.0) as u32;
    s.canvas.set_width(w);
    s.canvas.set_height(h);
    s.width = w as f32;
    s.height = h as f32;

    s.gl.viewport(0, 0, w as i32, h as i32);
    s.gl.uniform2f(s.u_res.as_ref(), s.width, s.height);
    let (anchor, dir) = light_rays_anchor_and_dir("top-center", s.width, s.height);
    s.gl.uniform2f(s.u_ray_pos.as_ref(), anchor[0], anchor[1]);
    s.gl.uniform2f(s.u_ray_dir.as_ref(), dir[0], dir[1]);
}

fn set_uniform_1f(gl: &GL, program: &WebGlProgram, name: &str, v: f32) {
    let loc = gl.get_uniform_location(program, name);
    gl.uniform1f(loc.as_ref(), v);
}

fn set_uniform_3f(gl: &GL, program: &WebGlProgram, name: &str, x: f32, y: f32, z: f32) {
    let loc = gl.get_uniform_location(program, name);
    gl.uniform3f(loc.as_ref(), x, y, z);
}

fn compile_shader(gl: &GL, shader_type: u32, source: &str) -> Option<WebGlShader> {
    let shader = gl.create_shader(shader_type)?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, GL::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Some(shader)
    } else {
        gl.delete_shader(Some(&shader));
        None
    }
}

fn link_program(gl: &GL, vert: &str, frag: &str) -> Option<WebGlProgram> {
    let vs = compile_shader(gl, GL::VERTEX_SHADER, vert)?;
    let fs = compile_shader(gl, GL::FRAGMENT_SHADER, frag)?;
    let program = gl.create_program()?;
    gl.attach_shader(&program, &vs);
    gl.attach_shader(&program, &fs);
    gl.link_program(&program);
    if gl
        .get_program_parameter(&program, GL::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Some(program)
    } else {
        gl.delete_program(Some(&program));
        None
    }
}
