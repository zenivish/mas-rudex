export const states = {draft:'Draf',todo:'Belum dimulai',doing:'Sedang dikerjakan',review:'Perlu review',ready:'Siap dikumpulkan',submitted:'Sudah dikumpulkan'};
export const levels = {high:'Tinggi',normal:'Normal',low:'Rendah'};
export type Item = {id:string|null;label:string;is_done:boolean};
export type Task = {
    id:string|null;title:string;course_id:string|null;status:keyof typeof states;priority:keyof typeof levels;
    due_at:number|null;submitted_at:number|null;requirements:string|null;description:string|null;
    work_type:string|null;submission_url:string|null;checklist:Item[];
  };
export type TaskSummary = Pick<Task,'title'|'course_id'|'due_at'|'priority'|'status'> & {
  id:string; steps:number; done:number;
};
export type Board = {courses:[string,string][];offset_seconds:number;tasks:TaskSummary[]};
