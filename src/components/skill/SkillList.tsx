import { Search } from 'lucide-react';
import { useAppStore } from '../../stores/app';
import { cn } from '../../lib/utils';
import { SkillCard } from './SkillCard';

export function SkillList() {
  const { skills, viewMode, discoverSkills, isDiscovering } = useAppStore();

  const sortedSkills = [...skills].sort((a, b) =>
    a.name.toLowerCase().localeCompare(b.name.toLowerCase()),
  );

  if (sortedSkills.length === 0) {
    return (
      <div className="h-full flex items-center justify-center text-slate-500">
        <div className="text-center">
          <Search className="w-12 h-12 mx-auto mb-4 opacity-50" />
          <p className="text-lg font-medium mb-2">No skills found</p>
          <p className="text-sm mb-4">Create a new skill or discover existing ones</p>
          <button
            onClick={() => discoverSkills()}
            disabled={isDiscovering}
            className="px-4 py-2 text-sm font-medium text-white bg-indigo-600 hover:bg-indigo-500 rounded-lg transition-colors disabled:opacity-50"
          >
            {isDiscovering ? 'Scanning...' : 'Discover Existing Skills'}
          </button>
        </div>
      </div>
    );
  }

  return (
    <div
      className={cn(
        'p-6 gap-4',
        viewMode === 'grid'
          ? 'grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4'
          : 'flex flex-col',
      )}
    >
      {sortedSkills.map((skill) => (
        <SkillCard key={skill.id} skill={skill} />
      ))}
    </div>
  );
}
