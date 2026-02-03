import { LayoutGrid, List, Plus } from 'lucide-react';
import { useAppStore } from '../../stores/app';
import { cn } from '../../lib/utils';
import { useState } from 'react';

export function Header() {
  const { viewMode, setViewMode, activeSceneId, scenes, createSkill } = useAppStore();
  const activeScene = scenes.find((s) => s.id === activeSceneId);

  const [showNew, setShowNew] = useState(false);
  const [newName, setNewName] = useState('');

  const handleCreate = async () => {
    if (!newName.trim()) return;
    await createSkill(newName.trim(), `---\nname: ${newName.trim()}\n---\n\n# ${newName.trim()}\n`);
    setNewName('');
    setShowNew(false);
  };

  return (
    <header className="h-16 bg-slate-900/50 backdrop-blur border-b border-slate-800 flex items-center justify-between px-6 select-none">
      <div>
        <h1 className="text-xl font-semibold text-white">
          {activeScene ? activeScene.name : 'All Skills'}
        </h1>
        <p className="text-sm text-slate-400">
          {activeScene ? 'Manage skills in this scene' : 'Overview of all available skills'}
        </p>
      </div>

      <div className="flex items-center gap-4">
        <div className="flex items-center bg-slate-800 rounded-lg p-1">
          <button
            onClick={() => setViewMode('grid')}
            className={cn(
              'p-1.5 rounded-md transition-all',
              viewMode === 'grid'
                ? 'bg-slate-700 text-white shadow-sm'
                : 'text-slate-400 hover:text-white',
            )}
          >
            <LayoutGrid className="w-4 h-4" />
          </button>
          <button
            onClick={() => setViewMode('list')}
            className={cn(
              'p-1.5 rounded-md transition-all',
              viewMode === 'list'
                ? 'bg-slate-700 text-white shadow-sm'
                : 'text-slate-400 hover:text-white',
            )}
          >
            <List className="w-4 h-4" />
          </button>
        </div>

        {showNew ? (
          <input
            autoFocus
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') handleCreate();
              if (e.key === 'Escape') setShowNew(false);
            }}
            onBlur={() => !newName && setShowNew(false)}
            className="bg-slate-800 border border-slate-700 rounded-lg px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
            placeholder="Skill name..."
          />
        ) : (
          <button
            onClick={() => setShowNew(true)}
            className="bg-indigo-600 hover:bg-indigo-500 text-white px-4 py-2 rounded-lg text-sm font-medium flex items-center gap-2 transition-colors"
          >
            <Plus className="w-4 h-4" />
            New Skill
          </button>
        )}
      </div>
    </header>
  );
}
