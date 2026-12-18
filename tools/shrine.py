"""Run in a fresh Blender background process to export one original shrine prop."""
from pathlib import Path
import json
import struct

import bpy

OUT = Path(__file__).resolve().parents[1] / "assets/generated/models/shrine.glb"


def material(name, rgba, metal):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = rgba
    mat.metallic = metal
    mat.roughness = .48
    return mat


def export():
    stone = material("Drowned slate", (.045, .105, .125, 1), .12)
    gold = material("Old brass", (.82, .43, .105, 1), .78)
    soul = material("Hollow glass", (.13, .83, .71, 1), .22)
    parts = []

    def add(name, mat):
        obj = bpy.context.object
        obj.name = name
        obj.data.materials.append(mat)
        parts.append(obj)

    for z, radius, height, mat in [(.09, .84, .18, stone), (.205, .67, .05, gold),
                                    (.44, .58, .42, stone), (.7, .68, .10, gold)]:
        bpy.ops.mesh.primitive_cylinder_add(vertices=12, radius=radius, depth=height,
                                           location=(0, 0, z))
        add("Sanctuary base", mat)
    bpy.ops.mesh.primitive_torus_add(major_segments=48, minor_segments=8,
                                    major_radius=.52, minor_radius=.04,
                                    rotation=(1.5707963, 0, 0), location=(0, 0, 1.22))
    add("Veil ring", gold)
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=.22, location=(0, 0, 1.22))
    bpy.context.object.scale.z = 1.65
    add("Memory", soul)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in parts:
        obj.select_set(True)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    result = bpy.ops.export_scene.gltf(filepath=str(OUT), export_format="GLB",
                                       use_selection=True, export_yup=True, export_apply=True)
    if "FINISHED" not in result:
        raise RuntimeError("GLB export failed")
    blob = OUT.read_bytes()
    magic, version, size, length, tag = struct.unpack_from("<4sIII4s", blob)
    if (magic, version, size, tag) != (b"glTF", 2, len(blob), b"JSON"):
        raise ValueError("invalid GLB header")
    scene = json.loads(blob[20:20 + length])
    if len(scene["meshes"]) != len(parts) or len(scene["materials"]) != 3:
        raise ValueError("incomplete shrine")
    print(f"Validated {OUT.name} with {len(parts)} meshes")


if __name__ == "__main__":
    export()
