import { useAppStore } from '../../stores/app';
import { cn } from '../../lib/utils';
import { Trash2 } from 'lucide-react';

export function SceneList() {
  const { scenes, activeSceneId, activateScene, deleteScene, setShowDiscoveryPanel } = useAppStore();

  const sorted = [...scenes].sort((a, b) =>
    a.name.toLowerCase().localeCompare(b.name.toLowerCase()),
  );

  const handleDelete = async (e: React.MouseEvent, id: string, name: string) => {
    e.stopPropagation();
    if (confirm(`Delete scene "${name}"?`)) {
      await deleteScene(id);
    }
  };

  const handleActivate = (id: string) => {
    setShowDiscoveryPanel(false);
    activateScene(id);
  };

  return (
    <div className="px-2 space-y-1">
      {sorted.map((scene) => (
        <div
          key={scene.id}
          role="button"
          tabIndex={0}
          onClick={() => handleActivate(scene.id)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              handleActivate(scene.id);
            }
          }}
          className={cn(
            'w-full flex items-center justify-between gap-2 px-3 py-2 text-sm font-medium rounded-md transition-colors group cursor-pointer',
            activeSceneId === scene.id
              ? 'bg-slate-800 text-white'
              : 'text-slate-400 hover:bg-slate-800/50 hover:text-white',
          )}
        >
          <div className="flex items-center gap-3 min-w-0">
            <div
              className="w-2 h-2 rounded-full shrink-0"
              style={{ backgroundColor: scene.color }}
            />
            <span className="truncate">{scene.name}</span>
          </div>
          <button
            onClick={(e) => handleDelete(e, scene.id, scene.name)}
            className="opacity-0 group-hover:opacity-100 p-1 text-slate-500 hover:text-red-400 transition-all"
          >
            <Trash2 className="w-3 h-3" />
          </button>
        </div>
      ))}
    </div>
  );
}
