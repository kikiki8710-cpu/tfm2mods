export function createDiagnostics(page){
 const client=crypto.randomUUID(),pending=new Set();let enabled=true;
 function log(event,detail={}){
  if(!enabled)return;
  const data={event,page,client,clientTime:new Date().toISOString(),elapsedMs:Math.round(performance.now()),detail};
  const task=fetch('/api/xr-log',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data),keepalive:true}).then(r=>{if(r.status===507)enabled=false;}).catch(()=>{}).finally(()=>pending.delete(task));
  pending.add(task);
 }
 window.addEventListener('error',e=>log('window_error',{message:e.message,file:e.filename,line:e.lineno,stack:e.error?.stack?.slice(0,2000)}));
 window.addEventListener('unhandledrejection',e=>log('unhandled_rejection',{message:String(e.reason?.message||e.reason),stack:e.reason?.stack?.slice(0,2000)}));
 document.addEventListener('visibilitychange',()=>log('document_visibility',{state:document.visibilityState}));
 log('page_loaded',{secureContext:isSecureContext,webxr:!!navigator.xr,emulated:!!globalThis.__xrDevice,browser:navigator.userAgent,chromeVersion:navigator.userAgent.match(/Chrome\/([\d.]+)/)?.[1]||null});
 return {log,client,flush:()=>Promise.allSettled([...pending])};
}

export class FrameClock {
 last=null;
 reset(){this.last=null;}
 step(now){
  if(!Number.isFinite(now)){this.last=null;return 0;}
  const previous=this.last;this.last=now;
  if(previous===null||now<previous)return 0;
  return Math.max(0,Math.min(.1,(now-previous)/1000));
 }
}

export function withTimeout(promise,ms,message){
 let timer;return Promise.race([promise,new Promise((_,reject)=>{timer=setTimeout(()=>reject(new Error(message)),ms);})]).finally(()=>clearTimeout(timer));
}

export class XRFlow {
 constructor({renderer,button,diagnostics,isReady,onEnter,onExit,onPose,onStatus,onError,clock}){
  Object.assign(this,{renderer,button,diagnostics,isReady,onEnter,onExit,onPose,onStatus,onError,clock});this.linkFailed=false;this.compatibilityPromise=null;this.allowCompatibility=false;this.ending=new WeakMap();this.ended=new WeakSet();
  this.session=null;this.busy=false;this.supported=null;this.supportChecking=false;this.supportGeneration=0;this.needsSupportCheck=false;this.contextLost=false;this.hasPose=false;this.recenterPending=false;this.lastPose=null;this.frames=0;this.poseFrames=0;this.renderedFrames=0;this.buttons=new Map();
  this.recheck=document.createElement('button');this.recheck.id='xr-recheck';this.recheck.className='xr-recheck';this.recheck.textContent='헤드셋 다시 확인';this.recheck.style.marginLeft='6px';button.insertAdjacentElement('afterend',this.recheck);
  this.recheck.onclick=()=>{this.diagnostics.log('button_recheck');this.checkSupport('button');};
  button.onclick=()=>{this.diagnostics.log('button_click',{ready:this.isReady(),supported:this.supported,checking:this.supportChecking});return this.session?this.end('button'):this.supported===null?this.checkSupport('entry_button'):this.enter();};
  navigator.xr?.addEventListener('devicechange',()=>{this.diagnostics.log('device_change',{inSession:!!this.session,busy:this.busy});if(this.session||this.busy){this.needsSupportCheck=true;return;}this.checkSupport('devicechange');});
  const canvas=renderer.domElement;
  canvas.addEventListener('webglcontextlost',e=>{e.preventDefault();if(this.busy||this.session)this.linkFailed=true;this.contextLost=true;this.diagnostics.log('context_lost',{status:e.statusMessage});this.onStatus(this.linkFailed?'이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다':'그래픽 연결이 끊겼습니다.');this.onError(new Error(this.linkFailed?'이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다 · WebGL 컨텍스트 손실':'WebGL 컨텍스트가 손실되었습니다.'));this.end('context_lost');this.refresh();});
  canvas.addEventListener('webglcontextrestored',()=>{this.contextLost=false;this.clock.reset();this.diagnostics.log('context_restored',{xrCompatible:this.compatible()});this.onStatus(this.linkFailed?'이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다':'그래픽 연결이 복원되었습니다.');this.refresh();});
  const gl=renderer.getContext(),nativeMake=gl.makeXRCompatible?.bind(gl);
  gl.makeXRCompatible=()=>{
   if(this.compatibilityPromise)return this.compatibilityPromise;
   if(!this.allowCompatibility)throw new Error('PC Link 버튼 없이 그래픽 전환을 호출할 수 없습니다.');
   diagnostics.log('make_xr_compatible_start',{explicitButton:true});
   this.compatibilityPromise=withTimeout(Promise.resolve().then(()=>{if(!nativeMake)throw Error('makeXRCompatible 미지원');return nativeMake();}),120000,'헤드셋 그래픽 전환이120초를 넘었습니다.').then(()=>{diagnostics.log('make_xr_compatible_ok',{xrCompatible:this.compatible()});if(!this.compatible())throw Error('헤드셋 그래픽 호환이 확인되지 않았습니다.');},e=>{diagnostics.log('make_xr_compatible_failed',{name:e.name,message:e.message});throw e;});
   return this.compatibilityPromise;
  };
  renderer.xr.addEventListener('sessionstart',()=>this.diagnostics.log('renderer_session_start'));
  renderer.xr.addEventListener('sessionend',()=>{this.clock.reset();this.diagnostics.log('renderer_session_end');});
  diagnostics.log('webgl_created',{attributes:renderer.getContext().getContextAttributes(),version:renderer.getContext().getParameter(renderer.getContext().VERSION)});
  this.refresh();
 }
 compatible(){return this.renderer.getContext().getContextAttributes()?.xrCompatible===true;}
 refresh(){
  const b=this.button;
  this.recheck.disabled=!navigator.xr||this.busy||!!this.session||this.supportChecking||this.contextLost;
  if(this.session&&!this.busy){b.disabled=false;b.textContent='VR 나가기';return;}
  b.disabled=true;
  if(this.contextLost){b.textContent='그래픽 연결 복원 중';return;}
  if(this.busy){b.textContent='VR 연결 중…';return;}
  if(!this.isReady()){b.textContent='자산 불러오는 중';return;}
  if(!navigator.xr){b.textContent='VR 미지원 브라우저';return;}
  if(this.supportChecking){b.textContent='헤드셋 응답 확인 중…';return;}
  if(this.supported===null){b.textContent='VR 지원 다시 확인';b.disabled=false;return;}
  if(!this.supported){b.textContent='헤드셋 미감지';return;}
  if(this.linkFailed){b.textContent='PC Link 그래픽 전환 실패';return;}
  b.textContent='VR로 들어가기';b.title=this.compatible()?'':'PC Link 로 VR 시도(그래픽이 잠깐 초기화됨)';b.disabled=false;
 }
 async checkSupport(reason='initial'){
  if(!navigator.xr){this.supported=false;this.refresh();return;}
  const generation=++this.supportGeneration,started=performance.now();this.supportChecking=true;this.refresh();
  this.diagnostics.log('support_check_start',{reason,generation,timeoutMs:120000});
  try{const supported=await withTimeout(navigator.xr.isSessionSupported('immersive-vr'),120000,'헤드셋 지원 확인이 120초를 넘었습니다. Link 준비 후 다시 확인해 주세요.');if(generation!==this.supportGeneration)return;this.supported=supported;this.diagnostics.log('support_check_result',{supported:this.supported,generation,durationMs:Math.round(performance.now()-started)});if(!supported)this.onStatus('헤드셋이 아직 감지되지 않았습니다. Link 준비 후 헤드셋 다시 확인을 눌러 주세요.');else if(!this.linkFailed)this.onStatus('일반 화면 준비 완료 · PC Link 버튼을 누르면 그래픽 전환을 한 번 시도합니다.');}
  catch(e){if(generation!==this.supportGeneration)return;this.supported=null;this.diagnostics.log('support_check_failed',{message:e.message,generation});this.onStatus(e.message);}
  finally{if(generation===this.supportGeneration){this.supportChecking=false;this.refresh();}}
 }
 async enter(){
  if(this.busy||this.session||this.contextLost||this.linkFailed)return;
  if(!this.isReady()){this.diagnostics.log('entry_blocked_loading');this.onStatus('자산을 불러오는 중입니다. 준비가 끝나면 VR에 들어갈 수 있습니다.');this.refresh();return;}
  if(!this.supported){await this.checkSupport();return;}
  if(!this.compatible()){
   this.busy=true;this.allowCompatibility=true;this.refresh();this.diagnostics.log('button_prepare_link');this.onStatus('PC Link 그래픽 전환을 한 번 시도합니다. 그래픽이 잠깐 초기화될 수 있습니다.');
   try{await this.renderer.getContext().makeXRCompatible();if(this.contextLost||this.linkFailed)throw Error('그래픽 전환 중 컨텍스트가 손실되었습니다.');this.onStatus('헤드셋 그래픽 준비가 됐습니다. VR로 들어가기를 다시 눌러 주세요.');}
   catch(e){this.linkFailed=true;this.diagnostics.log('link_prepare_failed',{name:e.name,message:e.message});this.onStatus('이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다');this.onError(new Error('이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다 · '+e.message));}
   finally{this.allowCompatibility=false;this.busy=false;this.refresh();}
   return;
  }
  this.busy=true;this.refresh();this.onStatus('VR 세션을 준비하고 있습니다. 약 35초 동안 검은 화면일 수 있으니 헤드셋을 벗지 말고 기다려 주세요.');this.diagnostics.log('button_enter');
  let session=null,cancelled=false;
  try{
   this.diagnostics.log('session_request_start');
   const request=navigator.xr.requestSession('immersive-vr',{requiredFeatures:['local-floor']});
   request.then(s=>{if(cancelled)this.finishSession(s).catch(()=>{});},()=>{});
   session=await withTimeout(request,120000,'VR 세션 생성 대기가 120초를 넘었습니다.');
   this.session=session;this.hasPose=false;this.recenterPending=true;this.frames=0;this.poseFrames=0;this.renderedFrames=0;this.firstFrame=false;this.lastPose=null;this.buttons.clear();this.metricsAt=performance.now();this.clock.reset();
   this.diagnostics.log('session_created',{visibility:session.visibilityState,blendMode:session.environmentBlendMode,enabledFeatures:Array.from(session.enabledFeatures||[])});
   session.addEventListener('visibilitychange',()=>this.diagnostics.log('session_visibility',{state:session.visibilityState}));
   session.addEventListener('end',()=>{this.ended.add(session);if(this.session!==session)return;this.diagnostics.log('session_ended',{frames:this.frames,poseFrames:this.poseFrames,renderedFrames:this.renderedFrames});this.session=null;this.busy=false;this.hasPose=false;this.lastPose=null;this.clock.reset();this.onExit();this.refresh();if(this.needsSupportCheck){this.needsSupportCheck=false;this.checkSupport('deferred_devicechange');}});
   this.onEnter();this.onStatus('VR 렌더러를 연결하고 있습니다.');
   const gl=this.renderer.getContext();
   const compatible=gl.getContextAttributes()?.xrCompatible===true;this.diagnostics.log('main_context_before_binding',{xrCompatible:compatible});
   this.allowCompatibility=true;this.diagnostics.log('set_session_start');
   const binding=this.renderer.xr.setSession(session);
   binding.then(()=>{if(cancelled)this.finishSession(session).catch(()=>{});},()=>{});
   await withTimeout(binding,120000,'VR 렌더러 연결이 120초를 넘었습니다.');
   if(this.session!==session)throw new Error('연결 도중 XR 세션이 종료되었습니다.');
   this.allowCompatibility=false;this.diagnostics.log('main_context_compatible',{xrCompatible:this.compatible()});this.diagnostics.log('set_session_ok');this.onStatus('첫 유효한 헤드셋 위치를 기다리고 있습니다.');
  }catch(e){
   cancelled=true;this.linkFailed=true;this.allowCompatibility=false;this.diagnostics.log('entry_failed',{name:e.name,message:e.message,stack:e.stack?.slice(0,2000)});
   this.onStatus('이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다');this.onError(new Error('이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다 · '+e.message));
   if(session){try{this.diagnostics.log('failed_session_end_start');await this.finishSession(session);this.diagnostics.log('failed_session_end_ok');}catch(endError){this.diagnostics.log('failed_session_end_failed',{message:endError.message});this.onError(new Error('VR 진입 실패 후 세션 종료도 실패했습니다: '+endError.message));}}
   if(this.session===session)this.session=null;
   this.onExit();
  }finally{this.allowCompatibility=false;this.busy=false;this.clock.reset();this.refresh();if(this.needsSupportCheck&&!this.session){this.needsSupportCheck=false;this.checkSupport('deferred_devicechange');}}
 }
 async end(reason='request'){
  const session=this.session;if(!session)return;
  this.diagnostics.log('session_end_requested',{reason});
  try{await this.finishSession(session);}catch(e){this.diagnostics.log('session_end_failed',{message:e.message});this.onError(e);}
 }
 finishSession(session){if(this.ended.has(session))return Promise.resolve();if(this.ending.has(session))return this.ending.get(session);const task=withTimeout(Promise.resolve().then(()=>session.end()),5000,'XR 세션 종료가 응답하지 않습니다.').catch(e=>{if(!this.ended.has(session))throw e;});this.ending.set(session,task);return task;}
 requestRecenter(reason='button'){this.recenterPending=true;this.diagnostics.log('recenter_requested',{reason});}
 beforeFrame(now,frame){
  if(!this.session||!frame)return;
  this.frames++;
  if(!this.firstFrame){this.firstFrame=true;this.diagnostics.log('first_frame',{timestamp:now});}
  let pose;
  try{const space=this.renderer.xr.getReferenceSpace();if(space)pose=frame.getViewerPose(space);}catch(e){this.poseError=e.message;}
  if(!pose)return;
  const p=pose.transform.position,q=pose.transform.orientation,values=[p.x,p.y,p.z,q.x,q.y,q.z,q.w];
  if(!values.every(Number.isFinite))return;
  this.poseFrames++;this.lastPose={position:[p.x,p.y,p.z],orientation:[q.x,q.y,q.z,q.w]};
  for(const source of this.session.inputSources){if(!['left','right'].includes(source.handedness))continue;const pressed=!!source.gamepad?.buttons[4]?.pressed;const key=source.handedness;if(pressed&&!this.buttons.get(key))this.requestRecenter(key==='left'?'X':'A');this.buttons.set(key,pressed);}
  if(!this.hasPose||this.recenterPending){const reason=this.hasPose?'recenter':'first_pose';this.onPose(this.lastPose,reason);this.diagnostics.log(reason,this.lastPose);this.hasPose=true;this.recenterPending=false;this.onStatus('VR 표시 중 · A/X: 테이블을 정면에 놓기');}
 }
 afterFrame(){
  if(!this.session)return;this.renderedFrames++;
  const now=performance.now();if(now-this.metricsAt<5000)return;
  const gl=this.renderer.getContext(),glErrors=[];for(let i=0;i<4;i++){const error=gl.getError();if(error===gl.NO_ERROR)break;glErrors.push(error);}
  this.diagnostics.log('frame_metrics',{frames:this.frames,poseFrames:this.poseFrames,renderedFrames:this.renderedFrames,pose:this.lastPose,drawCalls:this.renderer.info.render.calls,triangles:this.renderer.info.render.triangles,visibility:this.session.visibilityState,glErrors,contextLost:gl.isContextLost(),poseError:this.poseError||null});this.metricsAt=now;
 }
}
