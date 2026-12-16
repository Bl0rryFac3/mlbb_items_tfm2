// Rebuild all three original sprite sheets and their animation tracks with Node 22+.
// Each frame uses a 40px design grid at 2x. No input images or game assets.
import {crc32, deflateSync} from "node:zlib";
import {writeFileSync,readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
process.chdir(fileURLToPath(new URL("../",import.meta.url)));
const {cos,sin,PI,round,abs,max,min,pow}=Math, tau=PI*2;
function int(n){let b=Buffer.alloc(4);b.writeUInt32BE(n);return b}
function block(id,b){const v=Buffer.concat([Buffer.from(id),b]);return Buffer.concat([int(b.length),v,int(crc32(v))])}
const w=480,h=400;
function png(bytes){
 const head=Buffer.concat([int(w),int(h),Buffer.from([8,6,0,0,0])]);
 return Buffer.concat([Buffer.from("89504e470d0a1a0a","hex"),block("IHDR",head),block("IDAT",deflateSync(bytes,{level:9})),block("IEND",Buffer.alloc(0))]);
}
const palettes={
 power:[0x8e1642,0xff4143,0xff9b40,0xfff2a2],
 magic:[0x2b37a5,0x479bff,0x52f4ff,0xe6fcff],
 rock:[0x114c49,0x1db186,0x89ef70,0xe7ffc0]
};
const view="view/mlbb_effects.view_effects", registry=JSON.parse(readFileSync(view));
for(const [type,palette] of Object.entries(palettes)){
 const bytes=Buffer.alloc(h*(w*4+1)), anims={};
 let index=0;
 const key='mlbb_'+type+'_potion';
 for(const [tag,n,dt] of [['start',8,.065],['aura',16,.075],['end',6,.075]]){
  const frames=[];
  const name=tag==='aura'?key:'mlbb_'+type+'_'+tag;
  const list=tag==='aura'?registry.view_buffs:registry.view_effects;
  const def={type:tag==='aura'?'Animated':'Animation',name,anim:'asset/mlbb_items/effects/'+key,tag,z:1};
  if(tag!=='aura')def.is_follow=true;
  const old=list.findIndex(v=>v.name===name);
  if(old<0)list.push(def);else list[old]=def;
  for(let i=0;i<n;i++,index++){
   const fx=index%6*80, fy=Math.floor(index/6)*80;
   frames.push({duration:dt,data:{x:fx,y:fy,w:80,h:80}});
   const t=i/n, a=t*tau;
   function dot(x,y,k,alpha=1){
    x=round(x)+20;y=round(y)+(tag==="aura"?14:tag==="end"?15:17);
    if(x<0||x>39||y<0||y>39)throw Error("out of frame");
    const c=palette[k],v=(c*256+round(min(1,max(0,alpha))*255))>>>0;
    for(let r=0;r<2;r++)for(let s=0;s<2;s++)
     bytes.writeUInt32BE(v,(fy+y*2+r)*(w*4+1)+1+(fx+x*2+s)*4);
   }
   function star(x,y,level,alpha=1){
    for(let r=1;r<=level;r++)for(let [dx,dy] of [[r,0],[-r,0],[0,r],[0,-r]])dot(x+dx,y+dy,r===1?2:1,alpha*.84);
    dot(x,y,3,alpha);
   }
   function stone(x,y,f=1){
    for(const [dx,dy,k] of [[0,1,0],[-1,0,0],[1,0,1],[0,0,2],[0,-1,3],[1,-1,2]])dot(x+dx,y+dy,k,f);
   }
   function ring(rad,y,offset,opacity,arcs){
    for(let j=0;j<96;j++){
     const v=j/96,b=v*tau+offset,l=v*arcs%1;
     if(l>.71)continue;
     dot(rad*cos(b),y+rad*.35*sin(b),l<.12?2:1,opacity*(1-l));
    }
   }
   if(tag==='start'){
    const r=4+11*(1-pow(1-t,3)),opacity=min(1,2.5*(1-t));
    ring(r,7,a*.22,opacity,4);
    ring(r-2,6-8*t,-a*.2,opacity*.62,3);
    for(let p=0;p<8;p++){
     const b=p*PI/4+.25+t*.35, x=(r-2)*cos(b), y=6-t*(p%2===0?20:12)+(r*.24)*sin(b);
     if(type==='rock'&&p%2===0)stone(x,y,opacity);
     else if(type==='power'){dot(x,y+2,1,opacity*.62);dot(x,y+1,2,opacity);dot(x,y,3,opacity)}
     else star(x,y,p%2,opacity);
    }
   }else if(tag==='aura'){
    // The open centre keeps the champion and combat text readable.
    ring(10,7,a/2,.85,4);
    if(type==='power'){
     for(let k=0;k<7;k++){
      const q=(t+k/7)%1,x=(k%2?1:-1)*(8+(k%3)+1.4*sin(q*tau)),y=9-q*20;
      const glow=sin(q*PI);
      dot(x,y+2,0,glow*.65);dot(x,y+1,1,glow);
      dot(x,y,2,glow);if(k%2===0)dot(x+1,y-1,3,glow*.86);
     }
    }else if(type==='magic'){
     for(let k=0;k<3;k++){
      const b=a+k*tau/3;
      for(let j=3;j>=1;j--)dot(11*cos(b-.19*j),1+7*sin(b-.19*j),1,.72-.16*j);
      star(11*cos(b),1+7*sin(b),sin(2*b)>.4?2:1);
     }
    }else{
     for(let k=0;k<4;k++){
      const x=[-10,-7,7,10][k],y=(k===1||k===2?6:0)+1.7*sin(a+k*PI/2);
      dot(x,y+3,1,.5);stone(x,y);
     }
    }
   }else{
    const opacity=1-t;
    ring(10-5*t,7+t,a*.2,opacity,4);
    for(let k=0;k<6;k++){
     const b=k*tau/6,x=(10+3*t)*cos(b),y=2+5*sin(b)+(type==='rock'?8:-10)*t;
     if(type==='rock'&&i<2)stone(x,y,opacity);else star(x,y,i<2?1:0,opacity);
    }
   }
  }
  anims[tag]={frames};
 }
 writeFileSync('effects/'+key+'#sheet.png',png(bytes));
 writeFileSync('effects/'+key+'#anim.fanim',JSON.stringify({anims},null,2)+'\n');
}
writeFileSync(view,JSON.stringify(registry,null,2)+'\n');
