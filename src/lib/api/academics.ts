import { invoke } from '@tauri-apps/api/core';

export const pages = ['Jadwal','Mata kuliah','Dosen','Ruangan'] as const;
export type Page = typeof pages[number];
export const kinds = { lecture: 'Kuliah', lab: 'Praktikum', midterm: 'UTS', final: 'UAS', makeup: 'Pengganti' };

export type Lecturer = { id: string; name: string; phone: string | null; email: string | null; notes: string | null };
export type Room = { id: string; name: string; building: string | null };
export type Course = { id: string; name: string; code: string | null; section: string | null; credits: number | null; lecturer_ids: string[] };
export type Meeting = {
  id: string; course_id: string; room_id: string | null; kind: keyof typeof kinds;
  day: string; start: string; end: string; weekly: boolean; series:string|null; slot_date: string; cancelled: boolean;
};
export type AcademicEvent = {title:string; starts_on:string; ends_on:string; holiday:boolean};
export type AcademicData = { events:AcademicEvent[]; lecturers: Lecturer[]; rooms: Room[]; courses: Course[]; meetings: Meeting[] };
export const academicData = (semesterId: string, change: object | null = null) =>
  invoke<AcademicData | { conflicts: string[] }>('academic_data', {semesterId, change});
