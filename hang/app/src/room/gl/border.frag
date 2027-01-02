#version 300 es
precision highp float;

in vec2 v_pos;

uniform float u_radius;
uniform vec2 u_size;
uniform float u_opacity;
uniform bool u_filled;

out vec4 fragColor;

#include "./util/sdf.glsl"

void main() {
	// v_pos is 0-1 in the quad
	// u_size is the total bounds size (video + border on each side)

	// Calculate position from center of the bounds
	vec2 center = (v_pos - 0.5) * u_size;

	// Outer edge of the entire thing (edge of black border)
	float outerDist = roundedBoxSDF(center, u_size * 0.5, u_radius);

	// Discard anything outside the outer bounds
	if (outerDist > 1.0) {
		discard;
	}

	// Discard the interior covered by the opaque video/avatar when settled, leaving a 2px overlap under its AA edge.
	// Keep the interior filled while dragging (0.7 video opacity) or wobbling (separate deformed UV frames).
	if (!u_filled) {
		vec2 innerHalf = max(u_size * 0.5 - u_radius, vec2(0.0));
		if (roundedBoxSDF(center, innerHalf, u_radius) < -2.0) {
			discard;
		}
	}

	// Antialiasing only on the outer edge
	float aa = 1.0 - smoothstep(-1.0, 0.0, outerDist);

	fragColor = vec4(0.0, 0.0, 0.0, aa * u_opacity);
}
