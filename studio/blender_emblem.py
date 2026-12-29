"""
Headless Blender 5.3 Cycles renderer for the Alumnx AI Labs FDE Agent 3D Emblem.
Inspired by layered obsidian/liquid-chrome squircles on a studio drafting backdrop
with Alumnx ember-orange (#EA580C) inner rim specular glow.

Run headless:
  "C:/Program Files/Blender Foundation/Blender 5.3/blender.exe" --background --python studio/blender_emblem.py
"""
import math
import os
import bpy
import bmesh

OUT_PATH = os.path.abspath(
    os.path.join(os.path.dirname(__file__), "..", "web", "assets", "alumnx-prism-blender.png")
)
os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = 96
scene.cycles.use_denoising = True
scene.cycles.max_bounces = 8
scene.cycles.glossy_bounces = 6
scene.cycles.transmission_bounces = 6

scene.render.resolution_x = 1024
scene.render.resolution_y = 1024
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.render.film_transparent = False
scene.view_settings.view_transform = "AgX"
try:
    scene.view_settings.look = "AgX - Punchy"
except Exception:
    pass
scene.view_settings.exposure = 0.15

# Studio dark obsidian world so metallic speculars pop crisply
world = bpy.data.worlds.new("StudioWorld")
scene.world = world
world.use_nodes = True
wn = world.node_tree.nodes
wl = world.node_tree.links
wn.clear()
w_out = wn.new("ShaderNodeOutputWorld")
w_bg = wn.new("ShaderNodeBackground")
w_bg.inputs["Color"].default_value = (0.012, 0.014, 0.018, 1.0)
w_bg.inputs["Strength"].default_value = 0.65
wl.new(w_bg.outputs["Background"], w_out.inputs["Surface"])


def make_squircle_slab(name, size=1.45, depth=0.34, corner_r=0.36, bevel=0.075, loc=(0, 0, 0), rot=(0, 0, 0)):
    """Builds a smooth superellipse/rounded-square beveled 3D slab."""
    mesh = bpy.data.meshes.new(name + "_Mesh")
    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)

    bm = bmesh.new()
    steps = 16
    half = size / 2.0
    r = min(corner_r, half * 0.85)
    pts = []
    corners = [
        (half - r, half - r, 0.0, math.pi / 2.0),
        (-half + r, half - r, math.pi / 2.0, math.pi),
        (-half + r, -half + r, math.pi, 3.0 * math.pi / 2.0),
        (half - r, -half + r, 3.0 * math.pi / 2.0, 2.0 * math.pi),
    ]
    for cx, cy, a0, a1 in corners:
        for i in range(steps):
            a = a0 + (a1 - a0) * (i / steps)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))

    top_verts = [bm.verts.new((x, y, depth / 2.0)) for x, y in pts]
    bot_verts = [bm.verts.new((x, y, -depth / 2.0)) for x, y in pts]
    bm.faces.new(top_verts)
    bm.faces.new(list(reversed(bot_verts)))
    n = len(pts)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new([bot_verts[i], bot_verts[j], top_verts[j], top_verts[i]])

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.bevel(
        bm,
        geom=list(bm.edges),
        offset=bevel,
        segments=6,
        affect="EDGES",
        clamp_overlap=True,
    )
    bm.to_mesh(mesh)
    bm.free()

    for poly in mesh.polygons:
        poly.use_smooth = True

    obj.location = loc
    obj.rotation_euler = rot
    return obj


def make_pbr_mat(name, base_color, metallic=0.95, roughness=0.12, coat=0.5, emission=None, emission_strength=0.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*base_color, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
    if "Coat Roughness" in bsdf.inputs:
        bsdf.inputs["Coat Roughness"].default_value = 0.04
    if emission and emission_strength > 0:
        if "Emission Color" in bsdf.inputs:
            bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        if "Emission Strength" in bsdf.inputs:
            bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


# 1) Front slab: Polished liquid titanium / brushed chrome
mat_chrome = make_pbr_mat("LiquidChrome", (0.86, 0.88, 0.92), metallic=1.0, roughness=0.09, coat=0.8)
front_slab = make_squircle_slab(
    "FrontSquircle",
    size=1.42,
    depth=0.34,
    corner_r=0.38,
    bevel=0.085,
    loc=(-0.34, -0.26, 0.14),
    rot=(math.radians(16), math.radians(-18), math.radians(10)),
)
front_slab.data.materials.append(mat_chrome)

# 2) Rear slab: Smoked dark obsidian glass/anodized titanium
mat_obsidian = make_pbr_mat("AnodizedObsidian", (0.04, 0.055, 0.08), metallic=0.88, roughness=0.16, coat=0.9)
rear_slab = make_squircle_slab(
    "RearSquircle",
    size=1.42,
    depth=0.30,
    corner_r=0.38,
    bevel=0.08,
    loc=(0.36, 0.30, -0.24),
    rot=(math.radians(12), math.radians(-10), math.radians(-6)),
)
rear_slab.data.materials.append(mat_obsidian)

# 3) Precision Alumnx Ember-Orange Orbital Core Ring between the two slabs
bpy.ops.mesh.primitive_torus_add(
    major_radius=1.52,
    minor_radius=0.022,
    major_segments=128,
    minor_segments=32,
    location=(0.0, 0.02, -0.06),
    rotation=(math.radians(68), math.radians(-22), math.radians(14)),
)
ring_outer = bpy.context.active_object
for p in ring_outer.data.polygons:
    p.use_smooth = True
mat_ember = make_pbr_mat(
    "AlumnxEmber",
    (0.92, 0.30, 0.04),
    metallic=0.75,
    roughness=0.18,
    emission=(0.95, 0.32, 0.05),
    emission_strength=3.6,
)
ring_outer.data.materials.append(mat_ember)

# 4) Subtle secondary metallic calibration ring (inspired by v_05 blueprint)
bpy.ops.mesh.primitive_torus_add(
    major_radius=1.96,
    minor_radius=0.009,
    major_segments=128,
    minor_segments=20,
    location=(0.0, 0.02, -0.18),
    rotation=(math.radians(82), math.radians(14), math.radians(-12)),
)
ring_hair = bpy.context.active_object
for p in ring_hair.data.polygons:
    p.use_smooth = True
mat_hair = make_pbr_mat("SteelHairline", (0.55, 0.60, 0.68), metallic=1.0, roughness=0.22)
ring_hair.data.materials.append(mat_hair)

# 5) Deep matte graphite backdrop plane with subtle radial sheen
bpy.ops.mesh.primitive_plane_add(size=24.0, location=(0.0, 0.0, -2.2))
bg_plane = bpy.context.active_object
mat_bg = make_pbr_mat("ObsidianBackdrop", (0.015, 0.018, 0.025), metallic=0.15, roughness=0.55, coat=0.0)
bg_plane.data.materials.append(mat_bg)


def add_area_light(name, loc, target, energy, size_x, size_y, color=(1.0, 1.0, 1.0)):
    ld = bpy.data.lights.new(name, type="AREA")
    ld.energy = energy
    ld.shape = "RECTANGLE"
    ld.size = size_x
    ld.size_y = size_y
    ld.color = color
    lo = bpy.data.objects.new(name, ld)
    scene.collection.objects.link(lo)
    lo.location = loc
    direction = (
        target[0] - loc[0],
        target[1] - loc[1],
        target[2] - loc[2],
    )
    from mathutils import Vector
    lo.rotation_euler = Vector(direction).to_track_quat("-Z", "Y").to_euler()
    return lo


# High-contrast 3-point studio lighting (crisp silver key, cool cobalt fill, warm Alumnx ember rim)
add_area_light("KeySilver", (-3.8, 3.2, 4.4), (0, 0, 0), 420.0, 3.2, 2.2, (0.98, 0.99, 1.0))
add_area_light("RimEmber", (3.6, -2.8, 2.4), (0, 0, 0), 260.0, 2.6, 1.4, (1.0, 0.42, 0.14))
add_area_light("FillCobalt", (-2.6, -3.5, 1.8), (0, 0, 0), 110.0, 2.8, 2.0, (0.45, 0.65, 1.0))
add_area_light("TopStrip", (0.0, 0.4, 5.4), (0, 0, 0), 160.0, 4.2, 0.65, (1.0, 1.0, 1.0))

# Studio telephoto camera (85mm portrait/product compression)
cam_data = bpy.data.cameras.new("StudioCam")
cam_data.lens = 85.0
cam_data.dof.use_dof = True
cam_data.dof.focus_distance = 6.2
cam_data.dof.aperture_fstop = 4.0
cam = bpy.data.objects.new("StudioCam", cam_data)
scene.collection.objects.link(cam)
cam.location = (0.0, -0.35, 6.1)
from mathutils import Vector
cam.rotation_euler = Vector((0.0, 0.35, -6.1)).to_track_quat("-Z", "Y").to_euler()
scene.camera = cam

scene.render.filepath = OUT_PATH
bpy.ops.render.render(write_still=True)
print("BLENDER_RENDER_COMPLETE:", OUT_PATH)
