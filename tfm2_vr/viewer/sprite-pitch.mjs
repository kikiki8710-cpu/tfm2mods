export const defaults={sprite_pitch_factor:.45,sprite_pitch_max_deg:30,sprite_pitch_smoothing_seconds:.1,sprite_yaw_zenith_hold_cos:.07,sprite_yaw_max_speed_deg:360};
export function updateSpriteFacing(previous,delta,dt,config=defaults,structure=false){
 const distance=Math.hypot(delta.x,delta.y,delta.z),horizontal=Math.hypot(delta.x,delta.z);
 const elevation=Math.atan2(Math.max(0,delta.y),horizontal);
 const pitch=Math.min(config.sprite_pitch_factor*elevation,config.sprite_pitch_max_deg*Math.PI/180)*(structure?.5:1);
 const yaw=distance>1e-5&&horizontal/distance>config.sprite_yaw_zenith_hold_cos?Math.atan2(delta.x,delta.z):(previous?.yaw??0);
 if(!previous)return {pitch,yaw,elevation};
 const blend=1-Math.exp(-Math.max(0,Math.min(.1,dt))/Math.max(.001,config.sprite_pitch_smoothing_seconds));
 const turn=Math.atan2(Math.sin(yaw-previous.yaw),Math.cos(yaw-previous.yaw));
 const maxYaw=(config.sprite_yaw_max_speed_deg??360)*Math.PI/180*Math.max(0,Math.min(.1,dt));
 return {pitch:previous.pitch+(pitch-previous.pitch)*blend,yaw:previous.yaw+Math.max(-maxYaw,Math.min(maxYaw,turn*blend)),elevation};
}
