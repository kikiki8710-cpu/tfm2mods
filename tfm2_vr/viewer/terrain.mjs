import * as THREE from 'three';
export async function buildTerrain({group,texture,tableHeight}){
 const manifest=await fetch('/cache/terrain/manifest.json').then(r=>r.json()),data=await fetch(manifest.geometry).then(r=>r.json());
 const top=await texture(manifest.wallTop),leaves=await texture(manifest.bushTop);
 function geometry(src){const g=new THREE.BufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute(src.position,3));g.setAttribute('uv',new THREE.Float32BufferAttribute(src.uv,2));g.setAttribute('color',new THREE.Float32BufferAttribute(src.color,3));g.computeVertexNormals();return g;}
 const wallTop=new THREE.Mesh(geometry(data.meshes.wallTop),new THREE.MeshBasicMaterial({map:top,alphaTest:.12,side:THREE.DoubleSide}));
 const wallSide=new THREE.Mesh(geometry(data.meshes.wallSide),new THREE.MeshBasicMaterial({vertexColors:true,side:THREE.DoubleSide}));
 if(manifest.wallSide){const sideTexture=(await texture(manifest.wallSide)).clone();sideTexture.wrapS=sideTexture.wrapT=THREE.RepeatWrapping;sideTexture.needsUpdate=true;wallSide.material.map=sideTexture;wallSide.geometry.setAttribute('color',new THREE.Float32BufferAttribute(data.meshes.wallSide.shade,3));wallSide.material.needsUpdate=true;}
 const bushTop=new THREE.Mesh(geometry(data.meshes.bushTop),new THREE.MeshBasicMaterial({map:leaves,transparent:true,opacity:.48,depthWrite:false,alphaTest:.08,side:THREE.DoubleSide}));
 const bushSide=new THREE.Mesh(geometry(data.meshes.bushSide),new THREE.MeshBasicMaterial({vertexColors:true,transparent:true,opacity:.30,depthWrite:false,side:THREE.DoubleSide}));
 for(const [name,mesh] of Object.entries({wallTop,wallSide,bushTop,bushSide})){mesh.name=name;mesh.position.y=tableHeight+.001;group.add(mesh);}
 const rockGeometry=new THREE.IcosahedronGeometry(1,0),rockMaterial=new THREE.MeshBasicMaterial({vertexColors:false});
 const rocks=new THREE.InstancedMesh(rockGeometry,rockMaterial,data.rocks.length),matrix=new THREE.Matrix4(),q=new THREE.Quaternion(),v=new THREE.Vector3(),scale=new THREE.Vector3();
 data.rocks.forEach((r,i)=>{q.setFromEuler(new THREE.Euler(0,r.seed,0));v.set((r.x-640)*data.pixelScale,tableHeight+r.height*.38,(r.y-640)*data.pixelScale);scale.set(r.radius*1.2,r.height*.7,r.radius);matrix.compose(v,q,scale);rocks.setMatrixAt(i,matrix);rocks.setColorAt(i,new THREE.Color(...r.color).convertSRGBToLinear());});rocks.name='edgeRocks';group.add(rocks);
 const branches=[];
 function branch(a,b,r1,r2){const direction=new THREE.Vector3().subVectors(b,a),length=direction.length();const transform=new THREE.Matrix4();transform.compose(new THREE.Vector3().addVectors(a,b).multiplyScalar(.5),new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0,1,0),direction.normalize()),new THREE.Vector3(r1,length,r2));branches.push(transform);}
 for(const tree of data.trees){const x=(tree.x-640)*data.pixelScale,z=(tree.y-640)*data.pixelScale,h=tree.height,lean=(tree.seed%2?1:-1)*h*.1,base=new THREE.Vector3(x,tableHeight,z),tip=new THREE.Vector3(x+lean,tableHeight+h,z);branch(base,tip,.011,.010);for(let j=0;j<7;j++){const t=.34+j*.085,angle=j*2.4+tree.seed,origin=new THREE.Vector3(x+lean*t,tableHeight+h*t,z),length=h*(.42-j*.027),end=origin.clone().add(new THREE.Vector3(Math.cos(angle)*length,length*.45,Math.sin(angle)*length*.6));branch(origin,end,.0045-j*.0004,.004-j*.00035);const twig=end.clone().add(new THREE.Vector3(Math.cos(angle+.8)*length*.35,length*.35,Math.sin(angle+.8)*length*.3));branch(end,twig,.0018,.0018);}}
 const treeGeometry=new THREE.CylinderGeometry(.3,1,1,5),treeMaterial=new THREE.MeshBasicMaterial({color:0x4f4c3e}),trees=new THREE.InstancedMesh(treeGeometry,treeMaterial,branches.length);branches.forEach((m,i)=>trees.setMatrixAt(i,m));trees.name='edgeTrees';group.add(trees);
 group.name='fixedTerrain';group.userData={version:2,stepPixels:data.stepPixels,trees:data.trees.length,rocks:data.rocks.length,vertices:Object.values(data.meshes).reduce((s,m)=>s+m.position.length/3,0),estimated:true};
 return group.userData;
}
