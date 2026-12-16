// Three original, one-shot pixel animations on a 64 × 80 logical canvas.
// Run from any directory with Node 22.15+. Only the game's own view draws them.
import {crc32,deflateSync} from "node:zlib";
import {readFileSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
process.chdir(fileURLToPath(new URL("../",import.meta.url)));
const width=768,height=320;
function u32(n){const b=Buffer.alloc(4);b.writeUInt32BE(n);return b}
function chunk(key,data){
 const v=Buffer.concat([Buffer.from(key),data]);
 return Buffer.concat([u32(data.length),v,u32(crc32(v))]);
}
function png(bytes){
 const hdr=Buffer.concat([u32(width),u32(height),Buffer.from([8,6,0,0,0])]);
 return Buffer.concat([Buffer.from("89504e470d0a1a0a","hex"),chunk("IHDR",hdr),
  chunk("IDAT",deflateSync(bytes,{level:9})),chunk("IEND",Buffer.alloc(0))]);
}
const styles={
 ice:[0x183676,0x257bf5,0x40d5ff,0xb5ffff,0xffffff],
 flame:[0x9a250d,0xf95514,0xffac19,0xffed72,0xffffe1],
 bloody:[0x620e49,0xc91143,0xff2955,0xff94a5,0xfff0dc]
};
const view="view/mlbb_effects.view_effects",registry=JSON.parse(readFileSync(view));
const {cos,sin,PI,abs,round,min,max}=Math;
for(const [style,colors] of Object.entries(styles)){
 const key="mlbb_retribution_"+style,bytes=Buffer.alloc((width*4+1)*height),frames=[];
 for(let i=0;i<12;i++){
  const ox=(i%6)*128,oy=Math.floor(i/6)*160;
  frames.push({duration:i<3?.045:.06,data:{x:ox,y:oy,w:128,h:160}});
  function dot(x,y,k,alpha=1){
   x=round(x)+32;y=round(y)+40;
   if(x<0||x>=64||y<0||y>=80)throw Error("outside frame "+[x,y,i,style]);
   const rgba=(colors[k]*256+round(255*min(1,max(0,alpha))))>>>0;
   for(let a=0;a<2;a++)for(let b=0;b<2;b++)
    bytes.writeUInt32BE(rgba,(oy+2*y+a)*(width*4+1)+1+(ox+2*x+b)*4);
  }
  function spark(x,y,length,fade){
   for(let r=length;r>0;r--)for(const sign of [-1,1]){
    dot(x,y+r*sign,2,fade);if(r<length)dot(x+r*sign,y,3,fade);
   }
   dot(x,y,4,fade);
  }
  const t=max(0,(i-2)/10),fade=min(1,2.3*(1-t));
  // A broken ellipse marks the centre even against dark ground or a large mob.
  const radius=i<2?15-4*i:7+15*(1-(1-t)**3);
  for(let n=0;n<156;n++){
   if(n%39>30)continue;
   const a=n/78*PI+.15+t*.7,x=radius*cos(a),y=4+radius*.37*sin(a);
   dot(x,y+1,0,fade*.77);dot(x,y,n%39<10?3:2,fade);
  }
  // Split diamond falling toward the selected target, then an impact glint.
  if(i<=5){
   const bottom=[-14,-6,2,3,4,4][i],len=[22,28,37,33,22,13][i];
   for(let v=0;v<len;v++){
    const r=v/len,span=round((i<4?4:2)*min(r*3,(1-r)*2));
    for(let x=-span;x<=span;x++){
     const k=abs(x)===span?1:x===0?4:x<0?3:2;
     dot(x,bottom-v,k,i<=3?1:.58);
    }
    if(v>9 && v<len-3 && i<4)for(const side of [-1,1])dot(side*6,bottom-v+2,2,.67);
   }
   spark(0,bottom,i===2?6:3,1);
  }
  if(i<2)continue;
  if(style==="ice"){
   // Faceted, tapering splinters, each with a lit edge.
   for(const side of [-1,1])for(let j=0;j<3;j++){
    const dx=side*(.29+.28*j),dy=-1+j*.34;
    const len=(11+8*sin(t*PI))*(1-t*.55),offset=4+t*14;
    for(let v=0;v<len;v++){
     const span=round((2.4-t)*sin(v/len*PI));
     for(let n=-span;n<=span;n++){
      const x=(v+offset)*dx+n*dy,y=4+(v+offset)*dy-n*dx;
      dot(x,y,n===-span?1:n===span?3:n===0?4:2,fade);
     }
    }
   }
  }else if(style==="flame"){
   for(let j=-2;j<=2;j++){
    const x=j*(4+3*t),base=6-9*t*t-abs(j);
    const len=round((23-abs(j)*5)*(.65+.55*sin(t*PI))*(1-.47*t));
    for(let y=0;y<len;y++){
     const v=y/len,bend=x+v*(sin(v*6+t*10+j)*2+j*2);
     const span=round((3.7-1.3*t)*(1-v));
     for(let n=-span;n<=span;n++)
      dot(bend+n,base-y,abs(n)===span?1:v<.35?4:v<.68?3:2,fade);
    }
   }
  }else{
   // A red crescent curls upward, then breaks into falling droplets.
   for(let j=0;j<=92;j++){
    const a=j/92,angle=PI*(-.28+a*1.41-t*.70),r=11+8*t,span=round(4*sin(a*PI)*(1-.55*t));
    for(let n=-span;n<=span;n++){
     dot((r+n)*cos(angle),(r+n)*sin(angle)*.76-4-5*t,n===span?3:n===-span?0:n<0?1:2,fade);
    }
   }
  }
  for(let j=0;j<9;j++){
   const a=j*2*PI/9+.31,r=5+(15+j%3*3)*t,x=r*cos(a),y=r*.65*sin(a)-(style==="bloody"?26*t*(1-t):t*12);
   if(style==="ice")spark(x,y,j%2+1,fade);
   else{
    dot(x,y+(style==="bloody"?-2:2),1,fade*.7);dot(x,y,3,fade);
    dot(x,y+(style==="bloody"?-1:1),2,fade);
   }
  }
  if(i<=5)spark(0,0,6-i,1);
 }
 writeFileSync("effects/"+key+"#sheet.png",png(bytes));
 writeFileSync("effects/"+key+"#anim.fanim",JSON.stringify({anims:{strike:{frames}}},null,2)+"\n");
 const entry={type:"Animation",name:key,anim:"asset/mlbb_items/effects/"+key,tag:"strike",z:1,is_follow:false};
 const idx=registry.view_effects.findIndex(e=>e.name===key);
 if(idx<0)registry.view_effects.push(entry);else registry.view_effects[idx]=entry;
}
writeFileSync(view,JSON.stringify(registry,null,2)+"\n");
