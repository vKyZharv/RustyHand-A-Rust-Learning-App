<script lang="ts">
  import { onMount } from "svelte";
  import { EditorState, Prec } from "@codemirror/state";
  import { EditorView, keymap } from "@codemirror/view";
  import { basicSetup } from "codemirror";
  import { indentWithTab, undo, redo, undoDepth, redoDepth } from "@codemirror/commands";
  import { rust } from "@codemirror/lang-rust";
  import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
  import { tags as t } from "@lezer/highlight";

  let {
    missionKey,
    value,
    onChange,
    onRun,
    onHistoryChange,
  }: {
    missionKey: string;
    value: string;
    onChange: (next: string) => void;
    onRun: () => void;
    onHistoryChange?: (canUndo: boolean, canRedo: boolean) => void;
  } = $props();

  let host: HTMLDivElement;
  let view: EditorView | null = null;
  let activeKey = "";
  const stateCache = new Map<string, EditorState>();

  const oxbloodTheme = EditorView.theme(
    {
      "&": {
        height: "100%",
        backgroundColor: "#140c0e",
        color: "#f0e4df",
        fontSize: "12.5px",
        fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace",
      },
      ".cm-scroller": { overflow: "auto", lineHeight: "1.6" },
      ".cm-content": { padding: "12px 0", caretColor: "#dfa343" },
      ".cm-gutters": {
        backgroundColor: "#190f12",
        color: "#6e5257",
        borderRight: "1px solid #351f24",
      },
      ".cm-activeLine": { backgroundColor: "#241418" },
      ".cm-activeLineGutter": { backgroundColor: "#241418", color: "#dfa343" },
      ".cm-cursor": { borderLeftColor: "#dfa343" },
      "&.cm-focused .cm-selectionBackground, .cm-selectionBackground": {
        backgroundColor: "#542329",
      },
    },
    { dark: true }
  );

  const oxbloodHighlight = HighlightStyle.define([
    { tag: [t.keyword, t.controlKeyword, t.modifier], color: "#e85d63" },
    { tag: [t.typeName, t.className, t.macroName], color: "#dfa343" },
    { tag: [t.function(t.variableName), t.definition(t.variableName)], color: "#f5c97a" },
    { tag: [t.number, t.bool, t.constant(t.variableName)], color: "#d68c58" },
    { tag: t.string, color: "#7ec699" },
    { tag: t.comment, color: "#7a5e63", fontStyle: "italic" },
    { tag: t.operator, color: "#d49da4" },
  ]);

  function syncHistory(state: EditorState) {
    onHistoryChange?.(undoDepth(state) > 0, redoDepth(state) > 0);
  }

  function buildState(doc: string): EditorState {
    const runKeymap = Prec.highest(
      keymap.of([
        {
          key: "Mod-Enter",
          run: () => {
            onRun();
            return true;
          },
        },
        indentWithTab,
      ])
    );

    return EditorState.create({
      doc,
      extensions: [
        runKeymap,
        basicSetup,
        rust(),
        oxbloodTheme,
        syntaxHighlighting(oxbloodHighlight),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onChange(update.state.doc.toString());
          }
          syncHistory(update.state);
        }),
      ],
    });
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
    const initial = buildState(value);
    view = new EditorView({ state: initial, parent: host });
    syncHistory(initial);

    return () => {
      view?.destroy();
      view = null;
    };
  });

  $effect(() => {
    if (!view) return;
    if (missionKey !== activeKey) {
      if (activeKey) stateCache.set(activeKey, view.state);
      activeKey = missionKey;
      const cached = stateCache.get(missionKey);
      const nextState =
        cached && cached.doc.toString() === value ? cached : buildState(value);
      view.setState(nextState);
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
</script>

<div bind:this={host} class="min-h-0 flex-1 overflow-hidden"></div>
