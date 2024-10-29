#version 450
precision lowp float;
layout(location = 0) in vec3 fragColor;
layout(location = 1) in float mag;
layout(binding = 0) uniform sampler2D starTexture;

layout(location = 0) out vec4 outputColor;

void main() {
    float dist = length(gl_PointCoord - vec2(0.5));
    outputColor = texture(starTexture, gl_PointCoord) * vec4(fragColor, 1.0) * 3.0 * (0.5 - dist);
    // outputColor = vec4(fragColor, 1.0);
}
