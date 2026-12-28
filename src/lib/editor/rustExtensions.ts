import {
  autocompletion,
  closeBrackets,
  closeBracketsKeymap,
  completionKeymap,
  snippetCompletion,
  type Completion,
  type CompletionContext,
  type CompletionResult,
} from "@codemirror/autocomplete";
import { indentWithTab } from "@codemirror/commands";
import {
  bracketMatching,
  HighlightStyle,
  indentUnit,
  syntaxHighlighting,
} from "@codemirror/language";
import { highlightSelectionMatches } from "@codemirror/search";
import {
  RangeSet,
  RangeSetBuilder,
  StateEffect,
  StateField,
  type Extension,
  type Text,
} from "@codemirror/state";
import { EditorView, gutter, GutterMarker, keymap } from "@codemirror/view";
import { tags } from "@lezer/highlight";
import { invoke } from "@tauri-apps/api/core";

/* -------------------------------------------------------------------------- */
/* 1. Theme-Aware Syntax Highlighting (CSS Variables)                         */
/* -------------------------------------------------------------------------- */
export const rustSyntaxHighlight = syntaxHighlighting(
  HighlightStyle.define([
    { tag: [tags.keyword, tags.controlKeyword, tags.operatorKeyword, tags.definitionKeyword, tags.moduleKeyword], color: "var(--syn-keyword)" },
    { tag: [tags.typeName, tags.standard(tags.typeName), tags.className, tags.self], color: "var(--syn-type)" },
    { tag: [tags.string, tags.character, tags.special(tags.string)], color: "var(--syn-string)" },
    { tag: [tags.function(tags.variableName), tags.function(tags.propertyName), tags.macroName], color: "var(--syn-fn)" },
    { tag: [tags.comment, tags.lineComment, tags.blockComment], color: "var(--syn-comment)", fontStyle: "italic" },
    { tag: [tags.number, tags.bool, tags.atom], color: "var(--syn-number)" },
    { tag: [tags.labelName, tags.attributeName, tags.meta], color: "var(--syn-type)" },
    { tag: tags.operator, color: "var(--syn-keyword)" },
  ])
);

/* -------------------------------------------------------------------------- */
/* 2. Lightweight Rust Autocomplete & Snippets                                */
/* -------------------------------------------------------------------------- */
const RUST_COMPLETIONS: Completion[] = [
  // Snippets
  snippetCompletion("match ${expr} {\n    ${pattern} => ${result},\n    _ => ${fallback},\n}", {
    label: "match",
    type: "keyword",
    detail: "snippet",
  }),
  snippetCompletion("if let Some(${val}) = ${opt} {\n    ${}\n}", {
    label: "if let",
    type: "keyword",
    detail: "snippet",
  }),
  snippetCompletion("let Some(${val}) = ${opt} else {\n    return ${None};\n};", {
    label: "let else",
    type: "keyword",
    detail: "snippet",
  }),
  snippetCompletion("while let Some(${val}) = ${iter} {\n    ${}\n}", {
    label: "while let",
    type: "keyword",
    detail: "snippet",
  }),
  snippetCompletion("impl ${Type} {\n    pub fn ${name}(&self) -> ${Ret} {\n        ${}\n    }\n}", {
    label: "impl",
    type: "keyword",
    detail: "snippet",
  }),
  snippetCompletion("impl ${Trait} for ${Type} {\n    ${}\n}", {
    label: "impl for",
    type: "keyword",
    detail: "snippet",
  }),
  snippetCompletion("pub fn ${name}(${args}) -> ${Ret} {\n    ${}\n}", {
    label: "pub fn",
    type: "keyword",
    detail: "snippet",
  }),
  snippetCompletion("for ${item} in ${iter} {\n    ${}\n}", {
    label: "for",
    type: "keyword",
    detail: "snippet",
  }),

  // Common Macros
  snippetCompletion('format!("${}", ${arg})', { label: "format!", type: "function", detail: "macro" }),
  snippetCompletion("vec![${}]", { label: "vec!", type: "function", detail: "macro" }),
  { label: "todo!()", type: "function", detail: "macro" },
  snippetCompletion('println!("${}", ${arg});', { label: "println!", type: "function", detail: "macro" }),
  snippetCompletion("matches!(${val}, ${pattern})", { label: "matches!", type: "function", detail: "macro" }),
  snippetCompletion('write!(f, "${}", ${arg})', { label: "write!", type: "function", detail: "macro" }),

  // Standard Types & Constructors
  ...["Option", "Some", "None", "Result", "Ok", "Err", "String", "Vec", "HashMap",
      "Box", "Rc", "Arc", "RefCell", "Mutex", "Cow", "Ordering", "Self",
      "usize", "isize", "u8", "u16", "u32", "u64", "i32", "i64", "f64", "bool", "char"]
    .map((label): Completion => ({ label, type: "type" })),

  // Common Keywords & Method Helpers
  ...["let", "let mut", "pub", "fn", "struct", "enum", "trait", "where", "move", "dyn",
      "return", "break", "continue", "loop", "while", "else", "use", "true", "false"]
    .map((label): Completion => ({ label, type: "keyword" })),
  ...["iter()", "into_iter()", "iter_mut()", "filter()", "map()", "collect()", "copied()",
      "enumerate()", "unwrap_or()", "ok_or()", "map_err()", "push()", "pop()", "trim()",
      "to_string()", "to_lowercase()", "to_uppercase()", "split_whitespace()", "split_once()",
      "saturating_sub()", "borrow()", "borrow_mut()", "lock().unwrap()"]
    .map((label): Completion => ({ label, type: "method" })),
];

function rustCompletionSource(ctx: CompletionContext): CompletionResult | null {
  const word = ctx.matchBefore(/[\w!]+/);
  if (!word || (word.from === word.to && !ctx.explicit)) return null;
  return {
    from: word.from,
    options: RUST_COMPLETIONS,
    validFor: /^[\w!]*$/,
  };
}

/* -------------------------------------------------------------------------- */
/* 3. One-Click rustfmt Helper (Shift+Alt+F or Toolbar Button)                */
/* -------------------------------------------------------------------------- */
export async function formatEditorWithRustfmt(view: EditorView): Promise<string | null> {
  const current = view.state.doc.toString();
  try {
    const formatted = await invoke<string>("format_rust_code", { code: current });
    if (formatted === current) return null;
    const head = Math.min(view.state.selection.main.head, formatted.length);
    view.dispatch({
      changes: { from: 0, to: current.length, insert: formatted },
      selection: { anchor: head },
    });
    return null;
  } catch (err) {
    return typeof err === "string" ? err : String(err);
  }
}

/* -------------------------------------------------------------------------- */
/* 4. Sticky starter_code Diff Gutter                                         */
/* -------------------------------------------------------------------------- */
export const setStarterCodeEffect = StateEffect.define<string>();

class DiffBarMarker extends GutterMarker {
  constructor(private readonly kind: "added" | "modified") {
    super();
  }
  toDOM() {
    const el = document.createElement("div");
    el.className = `cm-diff-bar cm-diff-${this.kind}`;
    el.title = this.kind === "added" ? "Added line" : "Modified line";
    return el;
  }
}

const addedMarker = new DiffBarMarker("added");
const modifiedMarker = new DiffBarMarker("modified");

function computeDiffMarkers(starterLines: string[], doc: Text): RangeSet<GutterMarker> {
  const builder = new RangeSetBuilder<GutterMarker>();
  if (starterLines.length === 0) return builder.finish();

  const curLines: string[] = [];
  for (let i = 1; i <= doc.lines; i++) curLines.push(doc.line(i).text);

  const m = starterLines.length;
  const n = curLines.length;

  // LCS DP table (fast for mission files; guard huge buffers)
  if (m * n > 250_000) return builder.finish();
  const dp: Uint16Array[] = Array.from({ length: m + 1 }, () => new Uint16Array(n + 1));
  for (let i = m - 1; i >= 0; i--) {
    for (let j = n - 1; j >= 0; j--) {
      dp[i][j] =
        starterLines[i] === curLines[j]
          ? dp[i + 1][j + 1] + 1
          : Math.max(dp[i + 1][j], dp[i][j + 1]);
    }
  }

  // Backtrack to classify changed current lines as "modified" (replaced starter lines) vs "added"
  let i = 0;
  let j = 0;
  while (i < m || j < n) {
    if (i < m && j < n && starterLines[i] === curLines[j]) {
      i++;
      j++;
    } else {
      const startI = i;
      const startJ = j;
      while (i < m && (j === n || dp[i + 1][j] >= dp[i][j + 1])) i++;
      while (j < n && (i === m || dp[i][j + 1] > dp[i + 1][j])) j++;
      const removed = i - startI;
      for (let k = startJ; k < j; k++) {
        const line = doc.line(k + 1);
        builder.add(line.from, line.from, k - startJ < removed ? modifiedMarker : addedMarker);
      }
    }
  }

  return builder.finish();
}

const starterDiffField = StateField.define<{
  starter: string[];
  markers: RangeSet<GutterMarker>;
}>({
  create: () => ({ starter: [], markers: RangeSet.empty }),
  update(value, tr) {
    let starter = value.starter;
    let changed = tr.docChanged;
    for (const eff of tr.effects) {
      if (eff.is(setStarterCodeEffect)) {
        starter = eff.value.replace(/\r\n/g, "\n").split("\n");
        changed = true;
      }
    }
    if (!changed) return value;
    return { starter, markers: computeDiffMarkers(starter, tr.newDoc) };
  },
});

const starterDiffGutter: Extension = [
  starterDiffField,
  gutter({
    class: "cm-diff-gutter",
    markers: (view) => view.state.field(starterDiffField).markers,
  }),
];

/* -------------------------------------------------------------------------- */
/* 5. Combined Extension Bundle                                               */
/* -------------------------------------------------------------------------- */
export function rustEditorUpgrades(onFormatError?: (msg: string) => void): Extension[] {
  return [
    rustSyntaxHighlight,
    indentUnit.of("    "),
    bracketMatching(),
    closeBrackets(),
    highlightSelectionMatches({ minSelectionLength: 2 }),
    autocompletion({
      override: [rustCompletionSource],
      activateOnTyping: true,
    }),
    starterDiffGutter,
    keymap.of([
      indentWithTab,
      ...closeBracketsKeymap,
      ...completionKeymap,
      {
        key: "Shift-Alt-f",
        run: (view) => {
          formatEditorWithRustfmt(view).then((err) => {
            if (err && onFormatError) onFormatError(err);
          });
          return true;
        },
      },
    ]),
  ];
}
