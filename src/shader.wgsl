// This struct defines what data is passed from the Vertex Shader to the Fragment Shader
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
};

// 1. VERTEX SHADER: Executed once for each vertex (6 times for our rectangle)
// Its job is to tell the GPU tha the screen coordinate for every corner.
@vertex
fn vs_main(@builtin(vertex_index) in_vertex_index: u32) -> VertexOutput {
    var out: VertexOutput;

    // We define the 6 corners (2 triangles) directly in the shader
    var positions = array<vec2<f32>, 6>(
        vec2<f32>(-0.25,  0.4), // triangle 1: Top-Left
        vec2<f32>(-0.25, -0.4), // triangle 1: Bottom-Left
        vec2<f32>( 0.25, -0.4), // triangle 1: Bottom-Right

        vec2<f32>(-0.25,  0.4), // triangle 2: Arriba-Izquierda
        vec2<f32>( 0.25, -0.4), // triangle 2: Abajo-Derecha
        vec2<f32>( 0.25,  0.4)  // triangle 2: Arriba-Derecha
    );

    let pos = positions[in_vertex_index];
    // Convert the 2D position (x, y) into 4D GPU coordinates (x, y, z, w)
    out.clip_position = vec4<f32>(pos.x, pos.y, 0.0, 1.0);
    return out;
}

// 2. FRAGMENT SHADER: Executed once for every pixel within the triangles.
// The job is to decide what color to paint each pixel.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // We paint the rectangle (R, G, B, Alpha)
    return vec4<f32>(0.95, 0.75, 0.25, 1.0);
}