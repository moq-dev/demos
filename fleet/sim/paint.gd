extends RefCounted
## Small tileable surfaces generated once at startup. No editor import or font dependencies.

static func solid(color: Color, metal := 0.0, rough := 0.58) -> StandardMaterial3D:
    var mat := StandardMaterial3D.new()
    mat.albedo_color = color
    mat.metallic = metal
    mat.roughness = rough
    return mat

static func glow(color: Color, energy := 2.0) -> StandardMaterial3D:
    var mat := solid(color)
    mat.emission_enabled = true
    mat.emission = color
    mat.emission_energy_multiplier = energy
    return mat

static func texture(image: Image) -> ImageTexture:
    image.generate_mipmaps()
    return ImageTexture.create_from_image(image)

static func surface(kind: String, color: Color, repeat := Vector2.ONE) -> StandardMaterial3D:
    var rng := RandomNumberGenerator.new()
    rng.seed = kind.hash()
    var n := 256 if kind == "asphalt" else 128
    var albedo := Image.create_empty(n, n, false, Image.FORMAT_RGB8)
    var height := Image.create_empty(n, n, false, Image.FORMAT_RF)
    var rough := Image.create_empty(n, n, false, Image.FORMAT_R8)
    for y in n:
        var v := TAU * y / n
        var brush := rng.randf_range(-0.06, 0.06)
        for x in n:
            var u := TAU * x / n
            var grit := rng.randf() - 0.5
            var wear := sin(u * 2 + cos(v)) * cos(v * 3 + sin(u))
            var value := 0.0
            match kind:
                "asphalt":
                    value = 0.76 + grit * 0.33 + wear * 0.014
                    if grit > 0.46: value += 0.32
                "concrete":
                    value = 0.85 + brush + grit * 0.09 + wear * 0.014
                    if x == 0 or y == 0: value *= 0.52
                "metal":
                    value = 0.78 + grit * 0.055 + wear * 0.045 + clampf(sin(8 * u) * 2, -1, 1) * 0.15
                "wood":
                    value = 0.81 + brush + grit * 0.11 + sin(13 * v + sin(2 * u + v) * 2) * 0.09
                    if y % 32 == 0: value *= 0.56
            albedo.set_pixel(x, y, Color(value, value, value))
            height.set_pixel(x, y, Color(value, 0, 0))
            rough.set_pixel(x, y, Color(clampf(1.32 - value * 0.7 + grit * 0.18, 0, 1), 0, 0))
    height.bump_map_to_normal_map(2.8 if kind == "metal" else 0.65)
    var mat := solid(color, 0.32 if kind == "metal" else 0.0, 1.0)
    # BoxMesh packs its six faces into three columns and two rows.
    mat.uv1_scale = Vector3(repeat.x * 3, repeat.y * 2, 1)
    mat.albedo_texture = texture(albedo)
    mat.normal_enabled = true
    mat.normal_texture = texture(height)
    mat.roughness_texture = texture(rough)
    mat.roughness_texture_channel = BaseMaterial3D.TEXTURE_CHANNEL_RED
    return mat

# Five-bit rows of a stencil alphabet, shared by dock placards and vehicle numbers.
const GLYPHS := {
    "B": [30, 17, 17, 30, 17, 17, 30], "A": [14, 17, 17, 31, 17, 17, 17], "Y": [17, 17, 10, 4, 4, 4, 4],
    "0": [14, 17, 19, 21, 25, 17, 14], "1": [4, 12, 4, 4, 4, 4, 14], "2": [30, 1, 1, 14, 16, 16, 31],
    "3": [30, 1, 1, 14, 1, 1, 30], "4": [2, 6, 10, 18, 31, 2, 2], "5": [31, 16, 16, 30, 1, 1, 30],
    "6": [14, 16, 16, 30, 17, 17, 14]
}

static func placard(text: String, stripe: Color) -> StandardMaterial3D:
    var w := (text.length() * 6 + 5) * 4
    var image := Image.create_empty(w, 48, false, Image.FORMAT_RGB8)
    image.fill(Color("#101f32"))
    image.fill_rect(Rect2i(0, 0, w, 6), stripe)
    image.fill_rect(Rect2i(0, 42, w, 6), stripe)
    for i in text.length():
        if text[i] == " ": continue
        for row in 7:
            for col in 5:
                if GLYPHS[text[i]][row] & (16 >> col):
                    image.fill_rect(Rect2i(12 + i * 24 + col * 4, 10 + row * 4, 5, 5), Color.WHITE)
    var mat := solid(Color.WHITE)
    mat.albedo_texture = texture(image)
    mat.emission_enabled = true
    mat.emission_texture = mat.albedo_texture
    mat.emission = Color.BLACK
    mat.emission_energy_multiplier = 0.42
    return mat

static func contact() -> StandardMaterial3D:
    var image := Image.create_empty(64, 64, false, Image.FORMAT_RGBA8)
    for y in 64:
        for x in 64:
            var edge := Vector2(x - 31.5, y - 31.5).abs() / 32
            var fade := (1 - smoothstep(0.58, 1, maxf(edge.x, edge.y))) * (1 - smoothstep(0.6, 1.2, edge.length()))
            image.set_pixel(x, y, Color(0.015, 0.025, 0.045, 0.78 * fade))
    var mat := solid(Color.WHITE)
    mat.albedo_texture = texture(image)
    mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
    mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
    return mat
