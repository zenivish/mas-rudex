import { invoke, isTauri } from '@tauri-apps/api/core';

export const zones = {
  'Asia/Jakarta': 'WIB',
  'Asia/Makassar': 'WITA',
  'Asia/Jayapura': 'WIT'
};
export interface Input {
  label: string;
  starts_on: string;
  ends_on: string;
  time_zone: keyof typeof zones;
}
export interface Semester extends Input {
  id: string;
  state: 'active' | 'planned' | 'archived';
}

export const desktop = isTauri();
export const fetchAll = () => invoke<Semester[]>('list_semesters');
export const save = (id: string | null, data: Input) =>
  invoke<Semester[]>('save_semester', { id, data });
export const activate = (id: string) => invoke<Semester[]>('activate_semester', { id });
