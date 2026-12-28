<script lang="ts">
  import { onMount } from "svelte";
  import { EditorState, Prec } from "@codemirror/state";
  import { EditorView, keymap } from "@codemirror/view";
  import { basicSetup } from "codemirror";
  import { undo, redo, undoDepth, redoDepth } from "@codemirror/commands";
  import { rust } from "@codemirror/lang-rust";
  import { lintGutter, setDiagnostics } from "@codemirror/lint";
  import { toCmDiagnostics, type RustDiagnostic } from "#lib/editor/rustDiagnostics";
  import {
    formatEditorWithRustfmt,
    rustEditorUpgrades,
    setStarterCodeEffect,
  } from "#lib/editor/rustExtensions";

  let {
    missionKey,
    value,
    starterCode = "",
    diagnostics = [],
    onChange,
    onRun,
    onFormatError,
    onHistoryChange,
  }: {
    missionKey: string;
    value: string;
    starterCode?: string;
    diagnostics?: RustDiagnostic[];
    onChange: (next: string) => void;
    onRun: () => void;
    onFormatError?: (msg: string) => void;
    onHistoryChange?: (canUndo: boolean, canRedo: boolean) => void;
  } = $props();

  let host: HTMLDivElement;
  let view: EditorView | null = null;
  let activeKey = "";
  const stateCache = new Map<string, EditorState>();

  const baseTheme = EditorView.theme({
    "&": {
      height: "100%",
      backgroundColor: "var(--bg-editor)",
      color: "var(--text-main)",
      fontSize: "12.5px",
      fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace",
    },
    ".cm-scroller": { overflow: "auto", lineHeight: "1.6" },
    ".cm-content": { padding: "12px 0", caretColor: "var(--accent-gold)" },
    ".cm-gutters": {
      backgroundColor: "var(--bg-panel)",
      color: "var(--text-muted)",
      borderRight: "1px solid var(--border-soft)",
    },
    ".cm-activeLine": { backgroundColor: "var(--bg-card)" },
    ".cm-activeLineGutter": {
      backgroundColor: "var(--bg-card)",
      color: "var(--accent-gold)",
    },
    ".cm-cursor": { borderLeftColor: "var(--accent-gold)" },
  });

  function syncHistory(state: EditorState) {
    onHistoryChange?.(undoDepth(state) > 0, redoDepth(state) > 0);
  }

  function buildState(doc: string, starter: string): EditorState {
    const runKeymap = Prec.highest(
      keymap.of([
        {
          key: "Mod-Enter",
          run: () => {
            onRun();
            return true;
          },
        },
      ])
    );

    const state = EditorState.create({
      doc,
      extensions: [
        runKeymap,
        basicSetup,
        rust(),
        baseTheme,
        lintGutter(),
        ...rustEditorUpgrades((err) => onFormatError?.(err)),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onChange(update.state.doc.toString());
          }
          syncHistory(update.state);
        }),
      ],
    });

    return state.update({ effects: setStarterCodeEffect.of(starter) }).state;
  }

  export function doUndo() {
    if (!view) return;
    undo(view);
    view.focus();
    syncHistory(view.state);
  }

  export function doRedo() {
    if (!view) return;
    redo(view);
    view.focus();
    syncHistory(view.state);
  }

  export async function doFormat(): Promise<string | null> {
    if (!view) return null;
    const err = await formatEditorWithRustfmt(view);
    view.focus();
    syncHistory(view.state);
    return err;
  }

  export function getSelectionOrAll(): { text: string; wasSelection: boolean } {
    if (!view) return { text: value, wasSelection: false };
    const { from, to } = view.state.selection.main;
    if (from !== to) {
      return { text: view.state.sliceDoc(from, to), wasSelection: true };
    }
    return { text: view.state.doc.toString(), wasSelection: false };
  }

  export function insertAtCursor(text: string) {
    if (!view || !text) return;
    const { from, to } = view.state.selection.main;
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
    });
    view.focus();
  }

  onMount(() => {
    activeKey = missionKey;
    const initial = buildState(value, starterCode);
    view = new EditorView({ state: initial, parent: host });
    syncHistory(initial);

    return () => {
      view?.destroy();
      view = null;
    };
  });

  // Sync mission switches and external value changes (Reset / Memory restore)
  $effect(() => {
    if (!view) return;
    const currentStarter = starterCode;

    if (missionKey !== activeKey) {
      if (activeKey) stateCache.set(activeKey, view.state);
      activeKey = missionKey;
      const cached = stateCache.get(missionKey);
      const nextState =
        cached && cached.doc.toString() === value
          ? cached
          : buildState(value, currentStarter);
      view.setState(nextState);
      view.dispatch({ effects: setStarterCodeEffect.of(currentStarter) });
      syncHistory(nextState);
      return;
    }

    const currentDoc = view.state.doc.toString();
    if (value !== currentDoc) {
      view.dispatch({
        changes: { from: 0, to: currentDoc.length, insert: value },
      });
      syncHistory(view.state);
    }
  });

  // Sync inline rustc diagnostics whenever RunResult updates
  $effect(() => {
    if (!view) return;
    const _key = missionKey;
    const list = diagnostics;
    view.dispatch(setDiagnostics(view.state, toCmDiagnostics(view.state.doc, list)));
  });
</script>

<div bind:this={host} class="min-h-0 flex-1 overflow-hidden"></div>
