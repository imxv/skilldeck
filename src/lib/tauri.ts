import { invoke } from '@tauri-apps/api/core';
import type { Registry, Skill, Scene, DiscoveredSkill, AdoptRequest } from '../types';

export const skillAPI = {
  list: () => invoke<Skill[]>('list_skills'),
  create: (name: string, content: string) => invoke<Skill>('create_skill', { name, content }),
  update: (id: string, content: string) => invoke<Skill>('update_skill', { id, content }),
  delete: (id: string) => invoke<void>('delete_skill', { id }),
  togglePlatform: (id: string, platform: string, enabled: boolean) =>
    invoke<Skill>('toggle_skill_platform', { id, platform, enabled }),
  getContent: (id: string) => invoke<string>('get_skill_content', { id }),
  saveContent: (id: string, content: string) =>
    invoke<void>('save_skill_content', { id, content }),
  discover: () => invoke<DiscoveredSkill[]>('discover_skills'),
  adopt: (name: string, path: string, platforms: string[], isDir: boolean) =>
    invoke<Skill>('adopt_skill', { name, path, platforms, isDir }),
  adoptAll: (skills: AdoptRequest[]) =>
    invoke<Skill[]>('adopt_all_skills', { skills }),
};

export const sceneAPI = {
  list: () => invoke<Scene[]>('list_scenes'),
  create: (name: string, color: string) => invoke<Scene>('create_scene', { name, color }),
  update: (id: string, name: string, skills: string[], color: string) =>
    invoke<Scene>('update_scene', { id, name, skills, color }),
  delete: (id: string) => invoke<void>('delete_scene', { id }),
  activate: (id: string) => invoke<void>('activate_scene', { id }),
  updateBaseSkills: (ids: string[]) => invoke<string[]>('update_base_skills', { ids }),
};

export const registryAPI = {
  load: () => invoke<Registry>('load_registry'),
};
