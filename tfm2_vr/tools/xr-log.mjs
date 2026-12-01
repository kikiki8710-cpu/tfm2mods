import fs from 'node:fs';
import path from 'node:path';
export function boundedLog(file,limit=5*1024*1024){
 fs.mkdirSync(path.dirname(file),{recursive:true});let bytes=fs.existsSync(file)?fs.statSync(file).size:0;
 return {get bytes(){return bytes;},get full(){return bytes>=limit;},append(data){const line=JSON.stringify({...data,serverTime:new Date().toISOString()})+'\n',size=Buffer.byteLength(line);if(bytes+size>limit)return false;fs.appendFileSync(file,line);bytes+=size;return true;}};
}
