import { useState } from 'react';
import type { Skill } from '../../types';
import { useAppStore } from '../../stores/app';
import { PlatformToggle } from './PlatformToggle';
import { ConfirmDialog } from '../ui/ConfirmDialog';
import { Trash2 } from 'lucide-react';

interface SkillCardProps {
  skill: Skill;
}

export function SkillCard({ skill }: SkillCardProps) {
  const { selectSkill, deleteSkill } = useAppStore();
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false);

  const handleDelete = (e: React.MouseEvent) => {
    e.stopPropagation();
    setShowDeleteConfirm(true);
  };

  const confirmDelete = async () => {
    await deleteSkill(skill.id);
    setShowDeleteConfirm(false);
  };

  return (
    <div
      onClick={() => selectSkill(skill.id)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          selectSkill(skill.id);
        }
      }}
      role="button"
      tabIndex={0}
      className="bg-slate-800 border border-slate-700 rounded-xl p-4 hover:border-indigo-500/50 hover:bg-slate-800/80 transition-all cursor-pointer group focus:outline-none focus:ring-2 focus:ring-indigo-500"
    >
      <div className="flex justify-between items-start mb-3">
        <h3 className="font-semibold text-white group-hover:text-indigo-400 transition-colors truncate pr-2">
          {skill.name}
        </h3>
        <div className="flex items-center gap-1">
          <PlatformToggle
            skillId={skill.id}
            platform="claude_code"
            enabled={skill.platforms?.claude_code !== false}
          />
          <PlatformToggle
            skillId={skill.id}
            platform="codex"
            enabled={skill.platforms?.codex !== false}
          />
          <button
            onClick={handleDelete}
            className="p-1 rounded text-slate-600 hover:text-red-400 hover:bg-red-400/10 transition-colors"
          >
            <Trash2 className="w-4 h-4" />
          </button>
        </div>
      </div>

      <p className="text-slate-400 text-sm truncate mb-3">{skill.source_path}</p>

      <div className="flex flex-wrap gap-1">
        {skill.tags.map((tag) => (
          <span
            key={tag}
            className="text-xs bg-slate-900 text-slate-300 px-2 py-0.5 rounded border border-slate-700"
          >
            #{tag}
          </span>
        ))}
      </div>

      <ConfirmDialog
        open={showDeleteConfirm}
        title="卸载技能"
        message={`确定要卸载技能「${skill.name}」吗？这将从所有应用中移除该技能。`}
        confirmText="卸载"
        cancelText="取消"
        onConfirm={confirmDelete}
        onCancel={() => setShowDeleteConfirm(false)}
      />
    </div>
  );
}
