#version 450
precision lowp float;
layout(location = 0) in vec3 fragColor;

layout(location = 0) out vec4 outputColor;

void main() {
    // float dist = length(gl_PointCoord - vec2(0.5));
    // if (dist > 0.5)
    //     discard;
    outputColor = vec4(fragColor, 1.0);
}
