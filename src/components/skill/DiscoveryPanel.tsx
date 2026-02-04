import { useState } from 'react';
import { Bot, Code2, Download, Loader2, Search } from 'lucide-react';
import { useAppStore } from '../../stores/app';
import type { DiscoveredSkill } from '../../types';

function PlatformBadge({ platform }: { platform: string }) {
  const Icon = platform === 'claude_code' ? Bot : Code2;
  const label = platform === 'claude_code' ? 'Claude' : 'Codex';
  return (
    <span className="inline-flex items-center gap-1 text-xs px-2 py-0.5 rounded bg-slate-700 text-slate-300">
      <Icon className="w-3 h-3" />
      {label}
    </span>
  );
}

function DiscoveredSkillRow({ skill }: { skill: DiscoveredSkill }) {
  const { adoptSkill } = useAppStore();

  return (
    <div className="flex items-center justify-between p-3 bg-slate-800/50 rounded-lg border border-slate-700">
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2 mb-1">
          <span className="font-medium text-white truncate">{skill.name}</span>
          {skill.platforms.map((p) => (
            <PlatformBadge key={p} platform={p} />
          ))}
          {skill.is_dir && (
            <span className="text-xs px-1.5 py-0.5 rounded bg-slate-600 text-slate-400">dir</span>
          )}
        </div>
        <p className="text-xs text-slate-500 truncate font-mono">{skill.path}</p>
      </div>
      <button
        onClick={() => adoptSkill(skill)}
        className="ml-3 shrink-0 p-2 text-indigo-400 hover:bg-indigo-500/10 rounded-lg transition-colors"
        title="Adopt this skill"
      >
        <Download className="w-4 h-4" />
      </button>
    </div>
  );
}

export function DiscoveryPanel() {
  const {
    discoveredSkills,
    isDiscovering,
    discoverSkills,
    adoptAllSkills,
  } = useAppStore();

  const [isAdoptingAll, setIsAdoptingAll] = useState(false);

  const handleAdoptAll = async () => {
    if (discoveredSkills.length === 0 || isAdoptingAll) return;
    setIsAdoptingAll(true);
    try {
      await adoptAllSkills();
    } catch (e) {
      console.error('handleAdoptAll error:', e);
    } finally {
      setIsAdoptingAll(false);
    }
  };

  return (
    <div className="h-full flex flex-col p-6">
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-lg font-semibold text-white">Discover Skills</h2>
        <div className="flex items-center gap-2">
          {discoveredSkills.length > 0 && (
            <button
              onClick={handleAdoptAll}
              disabled={isAdoptingAll}
              className="flex items-center gap-2 px-3 py-1.5 text-sm font-medium text-white bg-indigo-600 hover:bg-indigo-500 rounded-lg transition-colors disabled:opacity-50"
            >
              {isAdoptingAll && <Loader2 className="w-4 h-4 animate-spin" />}
              {isAdoptingAll ? 'Adopting...' : `Adopt All (${discoveredSkills.length})`}
            </button>
          )}
          <button
            onClick={() => discoverSkills()}
            disabled={isDiscovering}
            className="flex items-center gap-2 px-3 py-1.5 text-sm font-medium text-white bg-slate-700 hover:bg-slate-600 rounded-lg transition-colors disabled:opacity-50"
          >
            {isDiscovering ? (
              <Loader2 className="w-4 h-4 animate-spin" />
            ) : (
              <Search className="w-4 h-4" />
            )}
            {isDiscovering ? 'Scanning...' : 'Scan'}
          </button>
        </div>
      </div>

      {discoveredSkills.length === 0 ? (
        <div className="flex-1 flex items-center justify-center text-slate-500">
          <div className="text-center">
            <Search className="w-12 h-12 mx-auto mb-3 opacity-50" />
            <p className="text-sm">Click Scan to find existing skills</p>
          </div>
        </div>
      ) : (
        <div className="flex-1 overflow-auto space-y-2">
          {discoveredSkills.map((skill) => (
            <DiscoveredSkillRow key={skill.name} skill={skill} />
          ))}
        </div>
      )}
    </div>
  );
}
