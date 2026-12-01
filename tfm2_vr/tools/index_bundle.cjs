const fs=require('fs'),path=require('path');
const bundle=process.argv[2]||'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/bundle.game_data';
const fd=fs.openSync(bundle,'r'),size=fs.fstatSync(fd).size;let pos=0;
function read(n){if(n<0||pos+n>size)throw Error('번들 범위 오류 '+pos);let b=Buffer.alloc(n);if(fs.readSync(fd,b,0,n,pos)!==n)throw Error('읽기 미완료');pos+=n;return b;}
function u32(){return read(4).readUInt32LE()}
const declared=u32(),rows=[],types={};
while(pos<size){const offset=pos,tl=u32();if(tl>1000)throw Error('유형 길이 오류 '+offset);const type=read(tl).toString('utf8'),kl=u32();if(kl>100000)throw Error('키 길이 오류 '+pos);const key=read(kl).toString('utf8'),length=u32(),dataOffset=pos;if(pos+length>size)throw Error('데이터 범위 오류');rows.push({type,key,length,offset:dataOffset});types[type]=(types[type]||0)+1;pos+=length;}
fs.closeSync(fd);fs.mkdirSync('_cache/assets',{recursive:true});fs.writeFileSync('_cache/assets/bundle_index.json',JSON.stringify({bundle,size,declared,count:rows.length,types,rows}));
console.log(JSON.stringify({declared,count:rows.length,types,ingame:rows.filter(r=>/ingame|champion/.test(r.key)).slice(0,45)},null,2));