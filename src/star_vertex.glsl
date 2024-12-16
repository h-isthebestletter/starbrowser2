#version 450

layout(location = 0) in vec3 inPos;
layout(location = 1) in float inBV;
layout(location = 2) in float inAbsMag;

layout(location = 0) out vec3 fragColor;
layout(location = 1) out float mag;
layout(location = 2) out float pointSize;

layout(set = 0, binding = 1) uniform Uniforms {
    vec3 starTranslation;
    float starScale;
    mat4 viewMatrix;
    mat4 projMatrix;
};

float saturate(float v) { return clamp(v, 0.0,       1.0);       }
vec2  saturate(vec2  v) { return clamp(v, vec2(0.0), vec2(1.0)); }
vec3  saturate(vec3  v) { return clamp(v, vec3(0.0), vec3(1.0)); }
vec4  saturate(vec4  v) { return clamp(v, vec4(0.0), vec4(1.0)); }

vec3 tempToColor(float temperatureInKelvins)
{
	vec3 retColor;

    temperatureInKelvins = clamp(temperatureInKelvins, 1000.0, 40000.0) / 100.0;

    if (temperatureInKelvins <= 66.0)
    {
        retColor.r = 1.0;
        retColor.g = saturate(0.39008157876901960784 * log(temperatureInKelvins) - 0.63184144378862745098);
    }
    else
    {
    	float t = temperatureInKelvins - 60.0;
        retColor.r = saturate(1.29293618606274509804 * pow(t, -0.1332047592));
        retColor.g = saturate(1.12989086089529411765 * pow(t, -0.0755148492));
    }

    if (temperatureInKelvins >= 66.0)
        retColor.b = 1.0;
    else if(temperatureInKelvins <= 19.0)
        retColor.b = 0.0;
    else
        retColor.b = saturate(0.54320678911019607843 * log(temperatureInKelvins - 10.0) - 1.19625408914);

    return retColor;
}

float bvToTemp(float bv) {
    float firstFrac = 1.0 / (0.92 * bv + 1.7);
    float secondFrac = 1.0 / (0.92 * bv + 0.62);
    return 4600.0 * (firstFrac + secondFrac);
}

float absMagToMag(float absMag) {
    return absMag + 5.0 * (
        log(distance(-starTranslation, inPos)) / log(10.0) - 1.0
    );
}

float absMagToSize(float absMag) {
    // return clamp(
    //     50.0 * pow(2.512, -0.3 * absMagToMag(absMag) - 1.5),
    //     1.0,
    //     200.0
    // );

    return 200.0 * pow(2.512, -0.3 * absMagToMag(absMag) - 1.8);
}

void main() {
    gl_Position = projMatrix * viewMatrix * vec4(inPos, 1.0);
    float temp = bvToTemp(inBV);

    fragColor = tempToColor(temp);
    mag = absMagToMag(inAbsMag);
    pointSize = absMagToSize(inAbsMag) * starScale;
    if (pointSize < 4.0) {
        gl_PointSize = 3.0;
    } else {
        gl_PointSize = pointSize;
    }
}
