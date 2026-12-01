const fs=require('fs'),crypto=require('crypto');
const idx=JSON.parse(fs.readFileSync('_cache/assets/bundle_index.json','utf8')),fd=fs.openSync(idx.bundle,'r'),report=[];
for(const [key,file] of [['asset/base/setting/champion_info','_cache/config/setting/champion_info_sheet.json'],['asset/base/text/champion','_cache/config/text/champion.i18n']]){
 const row=idx.rows.find(x=>x.key===key);if(!row)throw Error('원본 자료 키 없음 '+key);const data=Buffer.alloc(row.length);if(fs.readSync(fd,data,0,row.length,row.offset)!==row.length)throw Error('자료 읽기 미완료');fs.mkdirSync(require('path').dirname(file),{recursive:true});fs.writeFileSync(file,data);report.push({...row,file,sha256:crypto.createHash('sha256').update(data).digest('hex'),prefix:data.subarray(0,80).toString('utf8')});
}
fs.closeSync(fd);fs.writeFileSync('_tmp/logs/champion_reference_extracted.json',JSON.stringify(report,null,2));console.log(JSON.stringify(report));
