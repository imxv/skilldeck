export type Platform = 'claude_code' | 'codex';

export interface Skill {
  id: string;
  name: string;
  source_path: string;
  origin_path: string;
  origin_platform: string;
  tags: string[];
  managed: boolean;
  is_dir: boolean;
  platforms: Record<string, boolean>;
  created_at: string;
  updated_at: string;
}

export interface Scene {
  id: string;
  name: string;
  skills: string[];
  color: string;
}

export interface Settings {
  editor_mode: 'internal' | 'external';
  external_editor: string | null;
}

export interface Registry {
  version: number;
  skills: Record<string, Skill>;
  scenes: Record<string, Scene>;
  base_skills: string[];
  active_scene: string | null;
  settings: Settings;
}

export type ViewMode = 'grid' | 'list';

export interface DiscoveredSkill {
  name: string;
  path: string;
  content_path: string;
  platforms: string[];
  is_dir: boolean;
}

export interface AdoptRequest {
  name: string;
  path: string;
  platforms: string[];
  is_dir: boolean;
}
