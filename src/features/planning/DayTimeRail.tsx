import {useEffect,useRef,type CSSProperties,type ReactNode} from 'react';
type Timed={id:string;starts_at:number;ends_at:number};
export function DayTimeRail<T extends Timed>({day,entries,render}:{day:string;entries:T[];render:(entry:T,style:CSSProperties)=>ReactNode}){
 const viewport=useRef<HTMLDivElement>(null),positioned=useRef('');
 const midnight=new Date(`${day}T00:00:00`).getTime()/1000;
 const next=new Date(`${day}T00:00:00`);next.setDate(next.getDate()+1);const dayHours=(next.getTime()/1000-midnight)/3600;
 const hourHeight=72;
 const sorted=[...entries].sort((a,b)=>a.starts_at-b.starts_at),ends:number[]=[];
 const blocks=sorted.map(entry=>{const top=Math.max(0,(entry.starts_at-midnight)/3600*hourHeight),height=Math.max(64,(entry.ends_at-entry.starts_at)/3600*hourHeight-4);let lane=ends.findIndex(end=>end<=top);if(lane<0)lane=ends.length;ends[lane]=top+height+4;return {entry,top,height,lane}});
 const lanes=Math.max(1,ends.length);
 useEffect(()=>{if(viewport.current&&positioned.current!==day){const first=sorted[0];viewport.current.scrollTop=Math.max(0,(first?(first.starts_at-midnight)/3600-0.5:8)*hourHeight);if(first)positioned.current=day}},[day,entries.length]);
 return <div className="time-rail-viewport" ref={viewport} aria-label="每日时间条" tabIndex={0}><div className="time-rail" style={{height:dayHours*hourHeight+68}}>{Array.from({length:Math.ceil(dayHours)+1},(_,i)=><div className="rail-hour" key={i} style={{top:i*hourHeight}}><time>{i===dayHours?'24:00':new Date((midnight+i*3600)*1000).toLocaleTimeString('zh-CN',{hour:'2-digit',minute:'2-digit',hour12:false})}</time><span/></div>)}<ol>{blocks.map(({entry,top,height,lane})=>render(entry,{top,height,left:`calc(48px + (100% - 48px) * ${lane/lanes})`,width:`calc((100% - 48px) / ${lanes} - 6px)`}))}</ol></div></div>
}
