import { useEffect, useState } from 'react';
import Editor from '@monaco-editor/react';
import { Save, X } from 'lucide-react';
import { useAppStore } from '../../stores/app';

export function SkillEditor() {
  const { selectedSkillId, skills, editorContent, saveEditorContent, selectSkill } = useAppStore();
  const skill = skills.find((s) => s.id === selectedSkillId);
  const [value, setValue] = useState(editorContent);
  const [dirty, setDirty] = useState(false);

  useEffect(() => {
    setValue(editorContent);
    setDirty(false);
  }, [editorContent]);

  if (!skill) return null;

  const handleSave = async () => {
    await saveEditorContent(value);
    setDirty(false);
  };

  const handleChange = (val: string | undefined) => {
    setValue(val || '');
    setDirty(val !== editorContent);
  };

  return (
    <div className="flex flex-col h-full bg-slate-900 border-l border-slate-800">
      <div className="h-14 flex items-center justify-between px-4 border-b border-slate-800 shrink-0">
        <div className="min-w-0">
          <h2 className="text-base font-semibold text-white truncate">{skill.name}</h2>
          <span className="text-xs text-slate-500 font-mono truncate block">
            {skill.source_path}
          </span>
        </div>
        <div className="flex items-center gap-2 shrink-0">
          <button
            onClick={handleSave}
            disabled={!dirty}
            className={`p-2 rounded-lg transition-colors ${
              dirty
                ? 'text-indigo-400 hover:bg-indigo-500/10'
                : 'text-slate-600 cursor-not-allowed'
            }`}
            title="Save"
          >
            <Save className="w-5 h-5" />
          </button>
          <button
            onClick={() => selectSkill(null)}
            className="p-2 text-slate-400 hover:bg-slate-800 rounded-lg transition-colors"
            title="Close"
          >
            <X className="w-5 h-5" />
          </button>
        </div>
      </div>
      <div className="flex-1 min-h-0">
        <Editor
          height="100%"
          defaultLanguage="markdown"
          theme="vs-dark"
          value={value}
          onChange={handleChange}
          options={{
            minimap: { enabled: false },
            fontSize: 14,
            padding: { top: 16 },
            scrollBeyondLastLine: false,
            wordWrap: 'on',
          }}
        />
      </div>
    </div>
  );
}
