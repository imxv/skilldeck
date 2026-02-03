import { useAppStore } from '../../stores/app';
import { cn } from '../../lib/utils';
import { SkillCard } from './SkillCard';

export function SkillList() {
  const { skills, viewMode } = useAppStore();

  const sortedSkills = [...skills].sort((a, b) =>
    a.name.toLowerCase().localeCompare(b.name.toLowerCase()),
  );

  if (sortedSkills.length === 0) {
    return (
      <div className="h-full flex items-center justify-center text-slate-500">
        <div className="text-center">
          <p className="text-lg font-medium mb-1">No skills found</p>
          <p className="text-sm">Create a new skill to get started</p>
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
