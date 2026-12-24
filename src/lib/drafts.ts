import {call} from './ipc';
export type DraftModule='goals'|'tasks'|'ideas'|'knowledge';
export interface Draft {module:DraftModule;title:string;content:string;updated_at:string}
export const drafts={get:(module:DraftModule)=>call<Draft|null>('get_draft',{module}),save:(module:DraftModule,title:string,content:string)=>call<Draft>('save_draft',{module,title,content})};
