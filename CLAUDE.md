# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

SkillDeck is a Tauri 2.x desktop application for unified management of AI CLI Skills across multiple platforms (Claude Code, Codex). It provides a central repository for skill definitions with cross-platform symlink management.

**Tech Stack:** Rust (Tauri 2.x) backend + React 19 / TypeScript / Tailwind CSS frontend

## Build & Development Commands

```bash
# Full integrated development (recommended)
npm run tauri dev

# Frontend only
npm run dev              # Vite dev server on port 1420

# Production build
npm run tauri build      # Full app bundle

# Type check
npm run build            # TypeScript check + Vite bundle
```

## Architecture

### Data Flow
```
Frontend (React + Zustand) → IPC (src/lib/tauri.ts) → Tauri Commands → Services → File System
```

### Core Concepts

**Three-Tier Data Management:**
1. **Registry** (`~/.skilldeck/registry.json`): Single source of truth for all skills and scenes
2. **Central Repository** (`~/.skilldeck/skills/`): Unified storage for managed skills
3. **Platform Symlinks** (`~/.claude/skills/`, `~/.codex/skills/`): Platform-specific links

**Skill Lifecycle:** Discovery → Adoption → Registration → Cross-Platform Linking → Scene Management

**Scene Model:** `Active Skills = Base Skills ∪ Current Scene Skills`

### Backend Structure (src-tauri/src/)

| Directory | Purpose |
|-----------|---------|
| `commands/` | Tauri command handlers (IPC entry points) |
| `services/` | Business logic: skill_service, scene_service, registry_store, discovery_service, symlink_service |
| `adapters/` | Platform abstraction via `PlatformAdapter` trait (claude_code.rs, codex.rs) |
| `models/` | Data structures: Skill, Scene, Registry |
| `fs/` | Path resolution and symlink operations |

### Frontend Structure (src/)

| Directory | Purpose |
|-----------|---------|
| `stores/app.ts` | Zustand store (state + actions) |
| `lib/tauri.ts` | IPC wrapper for all backend calls |
| `components/skill/` | SkillList, SkillCard, SkillEditor, PlatformToggle, DiscoveryPanel |
| `components/scene/` | Scene management components |
| `types/` | TypeScript type definitions |

## Key Patterns

**Adding New Platforms:** Implement `PlatformAdapter` trait in `src-tauri/src/adapters/`

**IPC Convention:** All frontend-backend communication goes through `src/lib/tauri.ts` wrappers

**Skill Types:**
- `managed: true` → stored in central repository
- `managed: false` → external skill, registered in-place
- `is_dir: true` → directory-based skill (contains SKILL.md)
- `is_dir: false` → single .md file

## Documentation

**Plan changes must be documented in `plan.md`** - When modifying the implementation plan or design decisions, always read and update the root `plan.md` file to keep it in sync.

## Known Constraints

- `window.confirm()` doesn't work in Tauri 2.x WebView - avoid using it
- Symlink names: directories keep original name, files get `.md` extension
- Platform adapters auto-create skills directories if missing
