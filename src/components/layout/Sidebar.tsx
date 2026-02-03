import { Layers, Box, Settings, Plus, Search } from 'lucide-react';
import { useAppStore } from '../../stores/app';
import { cn } from '../../lib/utils';
import { SceneList } from '../scene/SceneList';
import { useState } from 'react';

export function Sidebar() {
  const { activeSceneId, activateScene, createScene, showDiscoveryPanel, setShowDiscoveryPanel } = useAppStore();
  const [showNewScene, setShowNewScene] = useState(false);
  const [newSceneName, setNewSceneName] = useState('');

  const handleCreateScene = async () => {
    if (!newSceneName.trim()) return;
    await createScene(newSceneName.trim(), '#3B82F6');
    setNewSceneName('');
    setShowNewScene(false);
  };

  return (
    <div className="w-64 bg-slate-900 border-r border-slate-800 flex flex-col h-full select-none">
      <div className="p-4 border-b border-slate-800">
        <div className="flex items-center gap-2 text-indigo-400 font-bold text-xl">
          <Box className="w-6 h-6" />
          <span>SkillDeck</span>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto py-4">
        <div className="px-4 mb-2 text-xs font-semibold text-slate-500 uppercase tracking-wider">
          Management
        </div>
        <nav className="space-y-1 px-2 mb-6">
          <button
            onClick={() => {
              setShowDiscoveryPanel(false);
              activateScene(null);
            }}
            className={cn(
              'w-full flex items-center gap-3 px-3 py-2 text-sm font-medium rounded-md transition-colors',
              !showDiscoveryPanel && activeSceneId === null
                ? 'bg-slate-800 text-white'
                : 'text-slate-400 hover:bg-slate-800/50 hover:text-white',
            )}
          >
            <Layers className="w-4 h-4" />
            All Skills
          </button>
          <button
            onClick={() => setShowDiscoveryPanel(!showDiscoveryPanel)}
            className={cn(
              'w-full flex items-center gap-3 px-3 py-2 text-sm font-medium rounded-md transition-colors',
              showDiscoveryPanel
                ? 'bg-slate-800 text-white'
                : 'text-slate-400 hover:bg-slate-800/50 hover:text-white',
            )}
          >
            <Search className="w-4 h-4" />
            Discover
          </button>
        </nav>

        <div className="px-4 mb-2 flex items-center justify-between">
          <span className="text-xs font-semibold text-slate-500 uppercase tracking-wider">
            Scenes
          </span>
          <button
            onClick={() => setShowNewScene(true)}
            className="text-slate-500 hover:text-white transition-colors"
          >
            <Plus className="w-4 h-4" />
          </button>
        </div>

        {showNewScene && (
          <div className="px-3 mb-2">
            <input
              autoFocus
              value={newSceneName}
              onChange={(e) => setNewSceneName(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') handleCreateScene();
                if (e.key === 'Escape') setShowNewScene(false);
              }}
              onBlur={() => !newSceneName && setShowNewScene(false)}
              className="w-full bg-slate-800 border border-slate-700 rounded px-2 py-1 text-sm text-white outline-none focus:border-indigo-500"
              placeholder="Scene name..."
            />
          </div>
        )}

        <SceneList />
      </div>

      <div className="p-4 border-t border-slate-800">
        <button className="flex items-center gap-3 text-slate-400 hover:text-white transition-colors text-sm font-medium">
          <Settings className="w-4 h-4" />
          Settings
        </button>
      </div>
    </div>
  );
}
