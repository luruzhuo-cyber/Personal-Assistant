import {call} from '../../lib/ipc';
export type Goal={id:string;parent_id:string|null;title:string;description:string;period_type:string;start_date:string|null;end_date:string|null;status:string};
export type Task={id:string;goal_id:string|null;title:string;notes:string;planned_date:string;status:string;sort_order:number;completed_at:string|null};
export type GoalForm=Omit<Goal,'id'>&{id:string|null};export type TaskForm=Omit<Task,'id'|'sort_order'|'completed_at'>&{id:string|null};
export const planning={goals:()=>call<Goal[]>('list_goals'),tasks:(day:string)=>call<Task[]>('list_tasks',{day}),saveGoal:(input:GoalForm)=>call<string>('save_goal',{input}),saveTask:(input:TaskForm)=>call<string>('save_task',{input}),deleteGoal:(id:string)=>call('delete_goal',{id}),deleteTask:(id:string)=>call('delete_task',{id}),move:(id:string,direction:number)=>call('move_task',{id,direction})};
export const today=()=>{const d=new Date();return `${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,'0')}-${String(d.getDate()).padStart(2,'0')}`};
