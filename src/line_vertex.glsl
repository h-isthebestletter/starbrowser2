#version 450

layout(location = 0) in vec3 inPos;

layout(set = 0, binding = 1) uniform Uniforms {
    vec3 starTranslation;
    float starScale;
    mat4 viewMatrix;
    mat4 projMatrix;
};

void main() {
    gl_Position = projMatrix * viewMatrix * vec4(inPos, 1.0);   
}
