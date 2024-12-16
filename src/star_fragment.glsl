#version 450
precision lowp float;
layout(location = 0) in vec3 fragColor;
layout(location = 1) in float mag;
layout(location = 2) in float pointSize;

layout(binding = 0) uniform sampler2D starTexture;

layout(location = 0) out vec4 outputColor;

void main() {
    // if (mag > 8.0)
    //     discard;
    if (pointSize == 3.0) {
        outputColor = vec4(fragColor, 1.0) * 1.4;
        return;
    }
    float dist = distance(vec2(0.5), gl_PointCoord);
    outputColor = texture(starTexture, gl_PointCoord) * vec4(fragColor, 1.0) * (1.5 - pow(dist, 0.3));
}
