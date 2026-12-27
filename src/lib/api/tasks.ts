export const states = {draft:'Draf',todo:'Belum dimulai',doing:'Sedang dikerjakan',review:'Perlu review',ready:'Siap dikumpulkan',submitted:'Sudah dikumpulkan'};
export const levels = {high:'Tinggi',normal:'Normal',low:'Rendah'};
export type Item = {id:string|null;label:string;is_done:boolean};
export type Task = {
    id:string|null;title:string;course_id:string|null;status:keyof typeof states;priority:keyof typeof levels;
    due_at:number|null;estimate_minutes:number|null;submitted_at:number|null;requirements:string|null;description:string|null;
    work_type:string|null;submission_url:string|null;checklist:Item[];
  };
export type TaskSummary = Pick<Task,'title'|'course_id'|'due_at'|'priority'|'status'|'estimate_minutes'> & {
  id:string; steps:number; done:number; remaining_minutes:number|null; slack_minutes:number|null;
};
export type Board = {courses:[string,string][];offset_seconds:number;tasks:TaskSummary[];priority_order:string[]};

export type Proposal={id:string|null;course:string;title:string;due:string;minutes:number|null};
export function duration(minutes:number) {
  if(minutes<60)return minutes+' menit';
  return Math.floor(minutes/60)+' jam'+(minutes%60?' '+minutes%60+' menit':'');
}
export function ranked(board:Board) {
  const map=new Map(board.tasks.map(t=>[t.id,t]));
  return board.priority_order.map(id=>map.get(id)!);
}
