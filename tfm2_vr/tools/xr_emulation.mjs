import fs from 'node:fs';
const bundle=fs.readFileSync('node_modules/iwer/build/iwer.min.js','utf8');
export async function installEmulator(target,options={}){
 const config={stereo:true,initialCompatible:true,initialSupport:null,forcePreflightLoss:false,forceMainIncompatible:false,forceMakeFailure:false,forceMainLoss:false,supportDelay:0,requestDelay:0,...options};
 await target.addInitScript({content:bundle+`;(${function(config){
  globalThis.__xrDevice=new IWER.XRDevice(IWER.metaQuest3);__xrDevice.stereoEnabled=config.stereo;
  // IWER의 자체 clear가 손실 GL의 COLOR_CLEAR_VALUE=null을 역참조한다. 화면 지우기는 three가 담당한다.
  __xrDevice.frameClearEnabled=false;__xrDevice.installRuntime({forceInstall:true});
  const contexts=new WeakMap(),directCompatible=new WeakSet();globalThis.__adapterReady=config.initialCompatible;globalThis.__compatCalls=[];globalThis.__forcedPreflightLoss=false;
  const getContext=HTMLCanvasElement.prototype.getContext,getAttributes=WebGL2RenderingContext.prototype.getContextAttributes;
  HTMLCanvasElement.prototype.getContext=function(type,options){const gl=getContext.call(this,type,type==='webgl2'?{...options,xrCompatible:false}:options);if(gl&&type==='webgl2')contexts.set(gl,{requested:options?.xrCompatible===true,preflight:this.dataset.xrPreflight==='true'});return gl;};
  WebGL2RenderingContext.prototype.getContextAttributes=function(){const value=getAttributes.call(this);if(!value)return value;const info=contexts.get(this);value.xrCompatible=!!((directCompatible.has(this)||(info?.requested&&__adapterReady))&&!(config.forceMainIncompatible&&!info?.preflight));return value;};
  WebGL2RenderingContext.prototype.makeXRCompatible=function(){
   const gl=this,info=contexts.get(gl);__compatCalls.push({preflight:!!info?.preflight,time:performance.now()});
   if(config.forceMainLoss){const ext=gl.getExtension('WEBGL_lose_context');ext.loseContext();setTimeout(()=>ext.restoreContext(),200);return Promise.reject(new DOMException('시험용 PC Link 컨텍스트 손실','InvalidStateError'));}
   if(config.forceMakeFailure)return Promise.reject(new DOMException('시험용 PC Link 전환 거절','InvalidStateError'));
   if(config.forcePreflightLoss&&info?.preflight&&!__forcedPreflightLoss){__forcedPreflightLoss=true;const ext=gl.getExtension('WEBGL_lose_context');gl.canvas.addEventListener('webglcontextrestored',()=>{__adapterReady=true;directCompatible.add(gl);},{once:true});ext.loseContext();setTimeout(()=>ext.restoreContext(),150);return Promise.reject(new DOMException('시험용 사전 어댑터 전환','InvalidStateError'));}
   __adapterReady=true;directCompatible.add(gl);return Promise.resolve();
  };
  globalThis.__supportDelay=config.supportDelay;globalThis.__supportResult=config.initialSupport;
  const support=navigator.xr.isSessionSupported.bind(navigator.xr);navigator.xr.isSessionSupported=async(...args)=>{globalThis.__supportStartedAt=performance.now();globalThis.__supportCallCount=(globalThis.__supportCallCount||0)+1;if(__supportDelay)await new Promise(r=>setTimeout(r,__supportDelay));return __supportResult===null?support(...args):__supportResult;};
  globalThis.__requestCalls=0;const request=navigator.xr.requestSession.bind(navigator.xr);navigator.xr.requestSession=async(...args)=>{__requestCalls++;if(config.requestDelay)await new Promise(r=>setTimeout(r,config.requestDelay));return request(...args);};
 }.toString()})(${JSON.stringify(config)});`});
}
