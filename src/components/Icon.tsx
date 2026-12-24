import {Minus,Pin,Settings,ChevronRight,ChevronLeft,Target,Plus,Link,Bell,Check,CalendarDays,SquareCheck,Layers,Zap,Play,Pause,Ellipsis,Search,Trash2,X,Pencil,Timer,KeyRound,Copy,Eye,EyeOff,Grid2X2} from 'lucide-react';
const icons={minus:Minus,pin:Pin,settings:Settings,chevron:ChevronRight,left:ChevronLeft,target:Target,plus:Plus,link:Link,bell:Bell,check:Check,calendar:CalendarDays,tasks:SquareCheck,layers:Layers,zap:Zap,play:Play,pause:Pause,more:Ellipsis,search:Search,trash:Trash2,x:X,pencil:Pencil,timer:Timer,key:KeyRound,copy:Copy,eye:Eye,eyeOff:EyeOff,tools:Grid2X2};
export function Icon({name}:{name:keyof typeof icons}){const Component=icons[name];return <Component size={20} strokeWidth={1.5} aria-hidden="true"/>}

