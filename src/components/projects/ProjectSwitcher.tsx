import { useEffect, useRef, useState } from "react";
import type { Project } from "../../types";
import {
  projectCreate,
  projectDelete,
  projectList,
  projectRename,
  projectSwitch,
} from "../../lib/tauri-commands";

export function ProjectSwitcher({
  activeProject,
  onProjectChange,
}: {
  activeProject: Project | null;
  onProjectChange: (project: Project) => void;
}) {
  const [open, setOpen] = useState(false);
  const [projects, setProjects] = useState<Project[]>([]);
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (open) {
      projectList().then(setProjects);
    }
  }, [open]);

  useEffect(() => {
    function handleClickOutside(e: MouseEvent) {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
        setRenamingId(null);
      }
    }
    document.addEventListener("mousedown", handleClickOutside);
    return () => document.removeEventListener("mousedown", handleClickOutside);
  }, []);

  async function handleNew() {
    const project = await projectCreate("Untitled");
    onProjectChange(project);
    setProjects((prev) => [project, ...prev]);
    setOpen(false);
  }

  async function handleSwitch(project: Project) {
    if (project.id === activeProject?.id) {
      setOpen(false);
      return;
    }
    const switched = await projectSwitch(project.id);
    onProjectChange(switched);
    setOpen(false);
  }

  function startRename(project: Project) {
    setRenamingId(project.id);
    setRenameValue(project.name);
  }

  async function commitRename(project: Project) {
    const name = renameValue.trim() || project.name;
    setRenamingId(null);
    if (name === project.name) return;
    await projectRename(project.id, name);
    setProjects((prev) => prev.map((p) => (p.id === project.id ? { ...p, name } : p)));
    if (activeProject?.id === project.id) {
      onProjectChange({ ...activeProject, name });
    }
  }

  async function handleDelete(project: Project) {
    const stillActive = await projectDelete(project.id);
    setProjects((prev) => {
      const next = prev.filter((p) => p.id !== project.id);
      return next.some((p) => p.id === stillActive.id) ? next : [stillActive, ...next];
    });
    if (activeProject?.id === project.id) {
      onProjectChange(stillActive);
    }
  }

  return (
    <div className="project-switcher" ref={rootRef}>
      <button type="button" className="project-switcher__trigger" onClick={() => setOpen((o) => !o)}>
        {activeProject?.name ?? "Project"}
        <span className="project-switcher__caret">▾</span>
      </button>
      {open && (
        <div className="project-switcher__menu">
          <button type="button" className="project-switcher__new" onClick={handleNew}>
            + New conversation
          </button>
          <ul className="project-switcher__list">
            {projects.map((project) => (
              <li key={project.id} className="project-switcher__item">
                {renamingId === project.id ? (
                  <input
                    autoFocus
                    className="project-switcher__rename-input"
                    value={renameValue}
                    onChange={(e) => setRenameValue(e.target.value)}
                    onBlur={() => commitRename(project)}
                    onKeyDown={(e) => {
                      if (e.key === "Enter") commitRename(project);
                      if (e.key === "Escape") setRenamingId(null);
                    }}
                  />
                ) : (
                  <button
                    type="button"
                    className={`project-switcher__item-btn ${
                      project.id === activeProject?.id ? "project-switcher__item-btn--active" : ""
                    }`}
                    onClick={() => handleSwitch(project)}
                  >
                    {project.name}
                  </button>
                )}
                <button
                  type="button"
                  className="project-switcher__icon-btn"
                  aria-label={`Rename ${project.name}`}
                  onClick={() => startRename(project)}
                >
                  ✎
                </button>
                <button
                  type="button"
                  className="project-switcher__icon-btn"
                  aria-label={`Delete ${project.name}`}
                  onClick={() => handleDelete(project)}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
