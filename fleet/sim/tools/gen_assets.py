#!/usr/bin/env python3
"""Build compact MIT-licensed glTF 2.0 fleet assets from deterministic primitives."""
from __future__ import annotations
import json, math, struct, sys
from pathlib import Path

class Builder:
    def __init__(self):
        self.buf=bytearray(); self.views=[]; self.accessors=[]; self.meshes=[]; self.nodes=[]
        self.materials=[]
    def align(self):
        self.buf.extend(b"\0"*((4-len(self.buf)%4)%4))
    def data(self, raw: bytes, target=None):
        self.align(); off=len(self.buf); self.buf.extend(raw)
        view={"buffer":0,"byteOffset":off,"byteLength":len(raw)}
        if target: view["target"]=target
        i=len(self.views); self.views.append(view); return i
    def accessor(self, view, typ, count, component=5126, minimum=None, maximum=None):
        a={"bufferView":view,"componentType":component,"count":count,"type":typ}
        if minimum is not None: a["min"]=minimum; a["max"]=maximum
        self.accessors.append(a); return len(self.accessors)-1
    def material(self, name, color, metallic=0.0, rough=0.45):
        self.materials.append({"name":name,"pbrMetallicRoughness":{"baseColorFactor":[*color,1],"metallicFactor":metallic,"roughnessFactor":rough}})
        return len(self.materials)-1
    def mesh(self, name, positions, normals, indices, material):
        p=struct.pack('<'+('f'*len(positions)),*positions); n=struct.pack('<'+('f'*len(normals)),*normals)
        if len(positions)//3 <= 65535:
            idx=struct.pack('<'+('H'*len(indices)),*indices); comp=5123
        else:
            idx=struct.pack('<'+('I'*len(indices)),*indices); comp=5125
        pv=self.data(p,34962); nv=self.data(n,34962); iv=self.data(idx,34963)
        count=len(positions)//3
        mins=[min(positions[i::3]) for i in range(3)]; maxs=[max(positions[i::3]) for i in range(3)]
        pa=self.accessor(pv,'VEC3',count,minimum=mins,maximum=maxs); na=self.accessor(nv,'VEC3',count); ia=self.accessor(iv,'SCALAR',len(indices),component=comp)
        self.meshes.append({"name":name,"primitives":[{"attributes":{"POSITION":pa,"NORMAL":na},"indices":ia,"material":material}]})
        return len(self.meshes)-1
    def node(self,name,mesh,translation=(0,0,0),scale=(1,1,1),rotation=None):
        n={"name":name,"mesh":mesh,"translation":list(translation),"scale":list(scale)}
        if rotation: n["rotation"]=list(rotation)
        self.nodes.append(n); return len(self.nodes)-1
    def save(self,path):
        self.align(); self.views[0]["byteLength"]=self.views[0]["byteLength"]
        doc={"asset":{"version":"2.0","generator":"moq-dev/demos fleet asset generator"},"scene":0,"scenes":[{"nodes":list(range(len(self.nodes))) }],"nodes":self.nodes,"meshes":self.meshes,"materials":self.materials,"buffers":[{"byteLength":len(self.buf)}],"bufferViews":self.views,"accessors":self.accessors}
        raw=json.dumps(doc,separators=(',',':')).encode(); raw += b' ' * ((4-len(raw)%4)%4)
        b=bytes(self.buf); b += b'\0' * ((4-len(b)%4)%4)
        out=b'glTF'+struct.pack('<II',2,12+8+len(raw)+8+len(b))+struct.pack('<II',len(raw),0x4E4F534A)+raw+struct.pack('<II',len(b),0x004E4942)+b
        Path(path).write_bytes(out)

def cube(b,name,size,mat,at=(0,0,0)):
    x,y,z=[v/2 for v in size]; verts=[]; norms=[]
    faces=[((0,0,1),[(-x,-y,z),(x,-y,z),(x,y,z),(-x,y,z)]),((0,0,-1),[(x,-y,-z),(-x,-y,-z),(-x,y,-z),(x,y,-z)]),((1,0,0),[(x,-y,z),(x,-y,-z),(x,y,-z),(x,y,z)]),((-1,0,0),[(-x,-y,-z),(-x,-y,z),(-x,y,z),(-x,y,-z)]),((0,1,0),[(-x,y,z),(x,y,z),(x,y,-z),(-x,y,-z)]),((0,-1,0),[(-x,-y,-z),(x,-y,-z),(x,-y,z),(-x,-y,z)])]
    for no,vs in faces:
        norms += list(no)*4
        for v in vs: verts += [v[0]+at[0],v[1]+at[1],v[2]+at[2]]
    inds=[]
    for i in range(6): inds += [4*i,4*i+1,4*i+2,4*i,4*i+2,4*i+3]
    return b.mesh(name,verts,norms,inds,mat)

def cylinder(b,name,r,h,mat,at=(0,0,0),segments=16):
    # Centered cylinder with outward-facing caps and sides. Placement is part of the
    # mesh for the fixed mast, lidar and gimbal pieces. Wheels and rotors use node
    # translations so they can spin around their own hubs instead of orbiting.
    verts=[]; norms=[]; inds=[]
    for y, normal in ((-h/2,(0,-1,0)), (h/2,(0,1,0))):
        for i in range(segments):
            a=2*math.pi*i/segments
            verts += [r*math.cos(a)+at[0], y+at[1], r*math.sin(a)+at[2]]
            norms += list(normal)
    for i in range(segments):
        a=2*math.pi*i/segments
        verts += [r*math.cos(a)+at[0], -h/2+at[1], r*math.sin(a)+at[2]]
        norms += [math.cos(a),0,math.sin(a)]
        verts += [r*math.cos(a)+at[0], h/2+at[1], r*math.sin(a)+at[2]]
        norms += [math.cos(a),0,math.sin(a)]
    bottom_center=len(verts)//3
    verts += [at[0], -h/2+at[1], at[2]]; norms += [0,-1,0]
    top_center=len(verts)//3
    verts += [at[0], h/2+at[1], at[2]]; norms += [0,1,0]
    for i in range(segments):
        j=(i+1)%segments
        # Bottom and top caps. The winding follows the declared outward normals.
        inds += [bottom_center,i,j, top_center,segments+j,segments+i]
        # Side wall, using the final two rings and outward-facing winding.
        a=2*segments+2*i; btm=2*segments+2*j; top=btm+1; atop=a+1
        inds += [a,top,btm, a,atop,top]
    return b.mesh(name,verts,norms,inds,mat)

def robot(out):
    b=Builder(); blue=b.material('robot blue',(0.04,0.23,0.48),0.62,0.28); dark=b.material('rubber',(0.018,0.022,0.026),0.05,0.7); orange=b.material('safety orange',(0.95,0.25,0.03),0.35,0.32); glass=b.material('sensor glass',(0.03,0.25,0.28),0.15,0.12)
    b.node('body',cube(b,'rounded body',(1.2,0.42,1.5),blue,at=(0,0.38,0)))
    b.node('sensor mast',cylinder(b,'mast',0.10,0.55,dark,at=(0,0.86,0)))
    b.node('lidar',cylinder(b,'lidar',0.20,0.08,glass,at=(0,1.15,0)))
    for x in (-0.66,0.66):
        for z in (-0.43,0.43): b.node('wheel',cylinder(b,'wheel',0.23,0.14,dark),translation=(x,0.24,z),rotation=(0,0,0.707,0.707))
    b.node('warning lamp',cylinder(b,'lamp',0.08,0.13,orange,at=(0,1.28,0)))
    b.save(out)

def drone(out):
    b=Builder(); body=b.material('carbon body',(0.045,0.055,0.07),0.82,0.24); arm=b.material('arm metal',(0.16,0.18,0.21),0.8,0.3); prop=b.material('propeller',(0.06,0.10,0.13),0.1,0.3); orange=b.material('safety orange',(1,0.25,0.02),0.35,0.3); glass=b.material('gimbal glass',(0.03,0.16,0.19),0.2,0.1)
    b.node('fuselage',cube(b,'fuselage',(0.72,0.20,0.46),body,at=(0,0.36,0)))
    b.node('battery',cube(b,'battery',(0.46,0.14,0.30),orange,at=(0,0.51,0)))
    for x in (-0.78,0.78):
        for z in (-0.58,0.58):
            arm_length=math.sqrt(x*x+z*z)
            arm_angle=math.atan2(-z,x)
            b.node('arm',cube(b,'arm',(arm_length,0.075,0.075),arm),translation=(x/2,0.39,z/2),rotation=(0,math.sin(arm_angle/2),0,math.cos(arm_angle/2)))
            b.node('motor',cylinder(b,'motor',0.10,0.16,arm),translation=(x,0.44,z))
            b.node('rotor',cube(b,'rotor',(0.62,0.025,0.055),prop),translation=(x,0.55,z))
            b.node('rotor blade',cube(b,'rotor blade',(0.055,0.025,0.62),prop),translation=(x,0.56,z))
    b.node('gimbal stem',cylinder(b,'gimbal stem',0.05,0.34,arm,at=(0,0.10,0)))
    b.node('gimbal camera',cube(b,'gimbal camera',(0.26,0.18,0.22),glass,at=(0,-0.07,0)))
    b.save(out)

def van(out):
    b=Builder(); body=b.material('van paint',(0.08,0.32,0.55),0.48,0.3); dark=b.material('rubber',(0.018,0.022,0.026),0.05,0.7); glass=b.material('window glass',(0.02,0.15,0.22),0.25,0.15); lamp=b.material('lamp',(1.0,0.78,0.26),0.05,0.25)
    b.node('van chassis',cube(b,'van chassis',(1.65,0.38,3.2),body,at=(0,0.56,0)))
    b.node('van cab',cube(b,'van cab',(1.5,0.78,1.18),body,at=(0,1.12,-0.68)))
    b.node('windshield',cube(b,'windshield',(1.25,0.43,0.04),glass,at=(0,1.20,-1.20)))
    for x in (-0.82,0.82):
        for z in (-1.05,1.05):
            b.node('wheel',cylinder(b,'wheel',0.28,0.18,dark),translation=(x,0.28,z),rotation=(0,0,0.707,0.707))
    b.node('headlamp left',cube(b,'headlamp',(0.36,0.12,0.04),lamp,at=(-0.48,0.58,-1.61)))
    b.node('headlamp right',cube(b,'headlamp',(0.36,0.12,0.04),lamp,at=(0.48,0.58,-1.61)))
    b.save(out)

if __name__=='__main__':
    root=Path(sys.argv[1] if len(sys.argv)>1 else '.')
    robot(root/'warehouse_robot.glb'); drone(root/'quadcopter_drone.glb'); van(root/'vehicle_delivery_van.glb')
