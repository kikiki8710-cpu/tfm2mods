import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import {boundedLog} from './xr-log.mjs';
const root = path.resolve(import.meta.dirname, '..');
const port = Number(process.env.PORT || 8793);
const log=boundedLog(path.join(root,'_tmp/logs/xr_client.ndjson')),requestLimit=16384;
const types = {'.html':'text/html; charset=utf-8','.mjs':'text/javascript; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.json':'application/json; charset=utf-8','.fanim':'application/json; charset=utf-8','.png':'image/png'};
const server = http.createServer((req,res)=>{
  res.setHeader('Cache-Control','no-store');
  if(req.method==='POST'&&req.url==='/api/xr-log'){
    if(req.headers.origin&&!new Set([`http://127.0.0.1:${port}`,`http://localhost:${port}`]).has(req.headers.origin)){res.writeHead(403).end();req.resume();return;}
    if(!String(req.headers['content-type']||'').startsWith('application/json')){res.writeHead(415).end();req.resume();return;}
    if(log.full){res.writeHead(507).end('진단 로그 크기 상한');req.resume();return;}
    if(Number(req.headers['content-length']||0)>requestLimit){res.writeHead(413).end();req.resume();return;}
    let size=0,chunks=[];
    req.on('data',chunk=>{size+=chunk.length;if(size<=requestLimit)chunks.push(chunk);});
    req.on('error',()=>{if(!res.headersSent)res.writeHead(400).end();});
    req.on('end',()=>{
      if(size>requestLimit){res.writeHead(413).end();return;}
      try{
        const data=JSON.parse(Buffer.concat(chunks).toString('utf8'));
        if(!data||typeof data!=='object'||Array.isArray(data)||typeof data.event!=='string'||data.event.length>80){res.writeHead(400).end();return;}
        if(!log.append(data)){res.writeHead(507).end('진단 로그 크기 상한');return;}
        res.writeHead(204).end();
      }catch{res.writeHead(400).end();}
    });return;
  }
  if (!['GET','HEAD'].includes(req.method)) {res.writeHead(405).end();return;}
  let url;
  try {url=decodeURIComponent(new URL(req.url,'http://127.0.0.1').pathname);} catch {res.writeHead(400).end();return;}
  let relative;
  if(url.startsWith('/cache/')) relative='_cache/'+url.slice(7);
  else if(url==='/test-vendor/iwer.js') relative='node_modules/iwer/build/iwer.module.js';
  else if(url.startsWith('/vendor/')) relative='node_modules/three/'+url.slice(8);
  else if(/^\/logs\/stage[0-5]_.*\.json$/.test(url)) relative='_tmp'+url;
  else if(url==='/') relative='viewer/index.html';
  else if(url.startsWith('/viewer/')) relative=url.slice(1);
  else {res.writeHead(404).end('파일 없음');return;}
  const full=path.resolve(root,relative);
  if(!full.startsWith(root+path.sep) || url.includes('..') || relative.split(/[\\/]/).some(x=>x.startsWith('.'))){res.writeHead(403).end();return;}
  let file=full, compressed=false;
  if(file.endsWith('.json')&&!fs.existsSync(file)&&fs.existsSync(file+'.gz')){file+='.gz';compressed=true;}
  fs.stat(file,(err,stat)=>{
    if(err||!stat.isFile()){res.writeHead(404).end('파일 없음');return;}
    res.setHeader('Content-Type',types[path.extname(full)]||'application/octet-stream');
    res.setHeader('Content-Length',stat.size);
    res.setHeader('Cache-Control','no-store');
    res.setHeader('X-Content-Type-Options','nosniff');
    if(compressed)res.setHeader('Content-Encoding','gzip');
    res.writeHead(200);
    if(req.method==='HEAD')res.end();else fs.createReadStream(file).pipe(res);
  });
});
server.listen(port,'127.0.0.1',()=>console.log(`로컬 뷰어 서버 http://127.0.0.1:${port} · PID ${process.pid}`));
