import type { Platform } from '../../types';
import { useAppStore } from '../../stores/app';
import { cn } from '../../lib/utils';
import { Bot, Code2 } from 'lucide-react';

interface PlatformToggleProps {
  skillId: string;
  platform: Platform;
  enabled: boolean;
}

export function PlatformToggle({ skillId, platform, enabled }: PlatformToggleProps) {
  const { togglePlatform } = useAppStore();

  const handleClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    togglePlatform(skillId, platform, !enabled);
  };

  const Icon = platform === 'claude_code' ? Bot : Code2;
  const title = platform === 'claude_code' ? 'Claude Code' : 'Codex';

  return (
    <button
      onClick={handleClick}
      title={`Toggle ${title}`}
      className={cn(
        'p-1 rounded transition-colors',
        enabled ? 'text-green-400 bg-green-400/10' : 'text-slate-600 hover:text-slate-400',
      )}
    >
      <Icon className="w-4 h-4" />
    </button>
  );
}
