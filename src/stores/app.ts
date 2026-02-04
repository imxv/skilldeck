import { create } from 'zustand';
import type { Skill, Scene, ViewMode, DiscoveredSkill } from '../types';
import { registryAPI, skillAPI, sceneAPI } from '../lib/tauri';

interface AppState {
  skills: Skill[];
  scenes: Scene[];
  baseSkills: string[];
  activeSceneId: string | null;
  selectedSkillId: string | null;
  editorContent: string;
  viewMode: ViewMode;
  isLoading: boolean;
  discoveredSkills: DiscoveredSkill[];
  isDiscovering: boolean;
  showDiscoveryPanel: boolean;

  loadRegistry: () => Promise<void>;
  selectSkill: (id: string | null) => Promise<void>;
  createSkill: (name: string, content: string) => Promise<void>;
  deleteSkill: (id: string) => Promise<void>;
  togglePlatform: (id: string, platform: string, enabled: boolean) => Promise<void>;
  saveEditorContent: (content: string) => Promise<void>;
  createScene: (name: string, color: string) => Promise<void>;
  deleteScene: (id: string) => Promise<void>;
  activateScene: (id: string | null) => Promise<void>;
  setViewMode: (mode: ViewMode) => void;
  discoverSkills: () => Promise<void>;
  adoptSkill: (discovered: DiscoveredSkill) => Promise<void>;
  adoptAllSkills: () => Promise<void>;
  setShowDiscoveryPanel: (show: boolean) => void;
}

export const useAppStore = create<AppState>((set, get) => ({
  skills: [],
  scenes: [],
  baseSkills: [],
  activeSceneId: null,
  selectedSkillId: null,
  editorContent: '',
  viewMode: 'grid',
  isLoading: false,
  discoveredSkills: [],
  isDiscovering: false,
  showDiscoveryPanel: false,

  loadRegistry: async () => {
    set({ isLoading: true });
    try {
      const registry = await registryAPI.load();
      set({
        skills: Object.values(registry.skills),
        scenes: Object.values(registry.scenes),
        baseSkills: registry.base_skills,
        activeSceneId: registry.active_scene,
      });
    } catch (e) {
      console.error('Failed to load registry:', e);
    } finally {
      set({ isLoading: false });
    }
  },

  selectSkill: async (id) => {
    if (id) {
      try {
        const content = await skillAPI.getContent(id);
        set({ selectedSkillId: id, editorContent: content });
      } catch {
        set({ selectedSkillId: id, editorContent: '' });
      }
    } else {
      set({ selectedSkillId: null, editorContent: '' });
    }
  },

  createSkill: async (name, content) => {
    try {
      const newSkill = await skillAPI.create(name, content);
      set((s) => ({ skills: [...s.skills, newSkill] }));
    } catch (e) {
      console.error('Failed to create skill:', e);
    }
  },

  deleteSkill: async (id) => {
    try {
      await skillAPI.delete(id);
      set((s) => ({
        skills: s.skills.filter((sk) => sk.id !== id),
        selectedSkillId: s.selectedSkillId === id ? null : s.selectedSkillId,
      }));
    } catch (e) {
      console.error('Failed to delete skill:', e);
    }
  },

  togglePlatform: async (id, platform, enabled) => {
    try {
      const updated = await skillAPI.togglePlatform(id, platform, enabled);
      set((s) => ({
        skills: s.skills.map((sk) => (sk.id === updated.id ? updated : sk)),
      }));
    } catch (e) {
      console.error('Failed to toggle platform:', e);
    }
  },

  saveEditorContent: async (content) => {
    const { selectedSkillId } = get();
    if (selectedSkillId) {
      try {
        await skillAPI.saveContent(selectedSkillId, content);
        set({ editorContent: content });
      } catch (e) {
        console.error('Failed to save content:', e);
      }
    }
  },

  createScene: async (name, color) => {
    try {
      const newScene = await sceneAPI.create(name, color);
      set((s) => ({ scenes: [...s.scenes, newScene] }));
    } catch (e) {
      console.error('Failed to create scene:', e);
    }
  },

  deleteScene: async (id) => {
    try {
      await sceneAPI.delete(id);
      set((s) => ({
        scenes: s.scenes.filter((sc) => sc.id !== id),
        activeSceneId: s.activeSceneId === id ? null : s.activeSceneId,
      }));
    } catch (e) {
      console.error('Failed to delete scene:', e);
    }
  },

  activateScene: async (id) => {
    try {
      if (id) {
        await sceneAPI.activate(id);
      }
      set({ activeSceneId: id });
    } catch (e) {
      console.error('Failed to activate scene:', e);
    }
  },

  setViewMode: (mode) => set({ viewMode: mode }),

  discoverSkills: async () => {
    set({ isDiscovering: true });
    try {
      const discovered = await skillAPI.discover();
      set({ discoveredSkills: discovered, showDiscoveryPanel: true });
    } catch (e) {
      console.error('Failed to discover skills:', e);
    } finally {
      set({ isDiscovering: false });
    }
  },

  adoptSkill: async (discovered) => {
    try {
      const newSkill = await skillAPI.adopt(
        discovered.name,
        discovered.content_path,
        discovered.platforms,
        discovered.is_dir
      );
      set((s) => ({
        skills: [...s.skills, newSkill],
        discoveredSkills: s.discoveredSkills.filter((d) => d.name !== discovered.name),
      }));
    } catch (e) {
      console.error('Failed to adopt skill:', e);
    }
  },

  adoptAllSkills: async () => {
    const { discoveredSkills } = get();
    if (discoveredSkills.length === 0) return;
    try {
      const adoptRequests = discoveredSkills.map((d) => ({
        name: d.name,
        path: d.content_path,
        platforms: d.platforms,
        is_dir: d.is_dir,
      }));
      console.log('Adopting skills:', adoptRequests);
      const adopted = await skillAPI.adoptAll(adoptRequests);
      console.log('Adopted skills:', adopted);
      set((s) => ({
        skills: [...s.skills, ...adopted],
        discoveredSkills: [],
      }));
    } catch (e) {
      console.error('Failed to adopt all skills:', e);
      throw e;
    }
  },

  setShowDiscoveryPanel: (show) => set({ showDiscoveryPanel: show }),
}));
