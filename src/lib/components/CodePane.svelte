<script lang="ts">
  import { store } from "#lib/state/mission.svelte.ts";
  import RustEditor from "#lib/components/RustEditor.svelte";

  let editorRef: RustEditor;
  let outputOpen = $state(true);
  let canUndo = $state(false);
  let canRedo = $state(false);
  let formatting = $state(false);
  let openDrawer = $state<"none" | "memory" | "clipboard">("none");
  let memoryLabel = $state("");
  let toast = $state("");

  const passedCount = $derived(
    store.result ? store.result.audits.filter((a) => a.passed).length : 0
  );

  const missionKey = $derived(
    `${store.activeProfileId}:${store.current?.id ?? "none"}`
  );

  function flash(msg: string) {
    toast = msg;
    setTimeout(() => {
      if (toast === msg) toast = "";
    }, 1800);
  }

  function showFormatError(err: string) {
    flash(err.includes("rustfmt not found") ? "rustfmt not found" : "Format failed (check syntax)");
  }

  async function handleFormat() {
    if (formatting) return;
    formatting = true;
    try {
      const err = await editorRef.doFormat();
      if (err) showFormatError(err);
      else flash("Formatted");
    } finally {
      formatting = false;
    }
  }

  async function handleCopy() {
    const { text, wasSelection } = editorRef.getSelectionOrAll();
    if (!text) return;
    store.pushClipboard(text);
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      /* in-app clipboard still captured it */
    }
    flash(wasSelection ? "Copied selection" : "Copied editor");
  }

  async function handlePaste() {
    let text = "";
    try {
      text = await navigator.clipboard.readText();
    } catch {
      text = store.clipboard[0] ?? "";
    }
    if (!text) {
      flash("Clipboard empty");
      return;
    }
    editorRef.insertAtCursor(text);
    flash("Pasted");
  }

  function handleSaveMemory(e: SubmitEvent) {
    e.preventDefault();
    store.saveMemory(memoryLabel);
    memoryLabel = "";
    flash("Saved to memory");
  }

  function loadFromMemory(code: string) {
    store.updateCode(code);
    openDrawer = "none";
    flash("Restored snapshot (Ctrl+Z to undo)");
  }

  function pasteFromHistory(snippet: string) {
    editorRef.insertAtCursor(snippet);
    openDrawer = "none";
    flash("Inserted snippet");
  }
</script>

<section
  class="relative flex h-full min-h-0 flex-col overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] font-mono text-xs"
>
  <div class="flex shrink-0 items-center justify-between gap-2 border-b border-[var(--border-soft)] bg-[var(--bg-card)] px-3 py-2">
    <div class="flex items-center gap-2">
      <span class="h-2 w-2 rounded-full bg-[var(--accent-gold)]"></span>
      <span class="font-sans text-xs font-semibold text-[var(--text-main)]">Editor</span>
      {#if toast}
        <span class="rounded bg-[var(--bg-root)] px-2 py-0.5 text-[10px] text-[var(--accent-gold)]">
          {toast}
        </span>
      {/if}
    </div>

    <div class="flex items-center gap-1.5">
      <button
        type="button"
        disabled={store.running}
        onclick={() => store.run()}
        class="cursor-pointer rounded bg-[var(--accent-red)] px-3 py-1.5 font-sans text-xs font-semibold text-white transition hover:brightness-110 disabled:cursor-wait disabled:opacity-50"
      >
        {store.running ? "Running..." : "▶ Run Mission [Ctrl + Enter]"}
      </button>
      <button
        type="button"
        disabled={!store.hasNext}
        onclick={() => store.nextChapter()}
        class="cursor-pointer rounded border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 py-1.5 font-sans text-xs text-[var(--text-main)] transition hover:border-[var(--accent-gold)] disabled:cursor-not-allowed disabled:opacity-40"
      >
        Next
      </button>
      <button
        type="button"
        onclick={() => store.reset()}
        class="cursor-pointer rounded border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 py-1.5 font-sans text-xs text-[var(--text-muted)] transition hover:text-[var(--text-main)]"
      >
        Reset
      </button>
    </div>
  </div>

  <div class="relative z-10 flex shrink-0 items-center justify-between gap-2 border-b border-[var(--border)] bg-[var(--bg-panel)] px-3 py-1.5 text-[11px]">
    <div class="flex items-center gap-1">
      <button
        type="button"
        disabled={!canUndo}
        title="Undo (Ctrl+Z)"
        onclick={() => editorRef.doUndo()}
        class="cursor-pointer rounded border border-[var(--border-soft)] bg-[var(--bg-card)] px-2 py-0.5 text-[var(--text-main)] hover:border-[var(--border)] disabled:cursor-not-allowed disabled:opacity-35"
      >
        ↶ Undo
      </button>
      <button
        type="button"
        disabled={!canRedo}
        title="Redo (Ctrl+Shift+Z)"
        onclick={() => editorRef.doRedo()}
        class="cursor-pointer rounded border border-[var(--border-soft)] bg-[var(--bg-card)] px-2 py-0.5 text-[var(--text-main)] hover:border-[var(--border)] disabled:cursor-not-allowed disabled:opacity-35"
      >
        ↷ Redo
      </button>

      <span class="mx-1 h-3.5 w-px bg-[var(--border)]"></span>

      <button
        type="button"
        title="Copy selection or full editor"
        onclick={handleCopy}
        class="cursor-pointer rounded border border-[var(--border-soft)] bg-[var(--bg-card)] px-2 py-0.5 text-[var(--text-muted)] hover:border-[var(--border)] hover:text-[var(--text-main)]"
      >
        Copy
      </button>
      <button
        type="button"
        title="Paste at cursor"
        onclick={handlePaste}
        class="cursor-pointer rounded border border-[var(--border-soft)] bg-[var(--bg-card)] px-2 py-0.5 text-[var(--text-muted)] hover:border-[var(--border)] hover:text-[var(--text-main)]"
      >
        Paste
      </button>

      <span class="mx-1 h-3.5 w-px bg-[var(--border)]"></span>

      <button
        type="button"
        disabled={formatting}
        title="Format with rustfmt (Shift+Alt+F)"
        onclick={handleFormat}
        class="cursor-pointer rounded border border-[var(--border-soft)] bg-[var(--bg-card)] px-2 py-0.5 text-[var(--text-muted)] hover:border-[var(--border)] hover:text-[var(--accent-gold)] disabled:cursor-wait disabled:opacity-40"
      >
        {formatting ? "Formatting..." : "Format"}
      </button>
    </div>

    <div class="flex items-center gap-1.5">
      <button
        type="button"
        onclick={() => (openDrawer = openDrawer === "clipboard" ? "none" : "clipboard")}
        class={[
          "cursor-pointer rounded border px-2 py-0.5 transition",
          openDrawer === "clipboard"
            ? "border-[var(--accent-gold)] bg-[var(--bg-card)] text-[var(--accent-gold)]"
            : "border-[var(--border-soft)] bg-[var(--bg-card)] text-[var(--text-muted)] hover:text-[var(--text-main)]",
        ]}
      >
        Clipboard ({store.clipboard.length})
      </button>
      <button
        type="button"
        onclick={() => (openDrawer = openDrawer === "memory" ? "none" : "memory")}
        class={[
          "cursor-pointer rounded border px-2 py-0.5 transition",
          openDrawer === "memory"
            ? "border-[var(--accent-gold)] bg-[var(--bg-card)] text-[var(--accent-gold)]"
            : "border-[var(--border-soft)] bg-[var(--bg-card)] text-[var(--text-muted)] hover:text-[var(--text-main)]",
        ]}
      >
        Memory ({store.memory.length})
      </button>
    </div>

    {#if openDrawer === "clipboard"}
      <div
        class="absolute right-3 top-9 w-80 overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] shadow-2xl"
      >
        <div class="flex items-center justify-between border-b border-[var(--border-soft)] bg-[var(--bg-card)] px-3 py-2 text-[10px] tracking-widest text-[var(--text-muted)] uppercase">
          <span>Clipboard History</span>
          {#if store.clipboard.length > 0}
            <button
              type="button"
              onclick={() => store.clearClipboard()}
              class="cursor-pointer text-[#f08c8e] hover:underline"
            >
              Clear
            </button>
          {/if}
        </div>
        <div class="max-h-56 overflow-y-auto p-1.5">
          {#if store.clipboard.length === 0}
            <div class="p-3 text-center text-[11px] text-[var(--text-muted)]">
              Use Copy to store snippets here.
            </div>
          {:else}
            {#each store.clipboard as clip, i (i)}
              <button
                type="button"
                onclick={() => pasteFromHistory(clip)}
                class="mb-1 block w-full cursor-pointer rounded border border-transparent bg-[var(--bg-editor)] p-2 text-left text-[10.5px] text-[var(--text-main)]/85 hover:border-[var(--accent-gold)]/60"
              >
                <div class="line-clamp-2 whitespace-pre-wrap break-all">{clip}</div>
              </button>
            {/each}
          {/if}
        </div>
      </div>
    {/if}

    {#if openDrawer === "memory"}
      <div
        class="absolute right-3 top-9 w-80 overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] shadow-2xl"
      >
        <div class="border-b border-[var(--border-soft)] bg-[var(--bg-card)] px-3 py-2 text-[10px] tracking-widest text-[var(--text-muted)] uppercase">
          Code Memory
        </div>

        <form
          onsubmit={handleSaveMemory}
          class="flex items-center gap-1.5 border-b border-[var(--border-soft)] p-2"
        >
          <input
            type="text"
            bind:value={memoryLabel}
            placeholder="Snapshot name (optional)..."
            maxlength="32"
            class="min-w-0 flex-1 rounded border border-[var(--border)] bg-[var(--bg-editor)] px-2 py-1 text-[11px] text-[var(--text-main)] outline-none focus:border-[var(--accent-gold)]"
          />
          <button
            type="submit"
            class="cursor-pointer rounded bg-[var(--accent-gold)] px-2.5 py-1 font-sans text-[11px] font-semibold text-[#170e10] hover:brightness-110"
          >
            Save
          </button>
        </form>

        <div class="max-h-56 overflow-y-auto p-1.5">
          {#if store.memory.length === 0}
            <div class="p-3 text-center text-[11px] text-[var(--text-muted)]">
              No saved snapshots yet.
            </div>
          {:else}
            {#each store.memory as item (item.id)}
              <div class="mb-1 flex items-center justify-between gap-1 rounded bg-[var(--bg-editor)] px-2 py-1.5">
                <button
                  type="button"
                  onclick={() => loadFromMemory(item.code)}
                  class="min-w-0 flex-1 cursor-pointer text-left hover:text-[var(--accent-gold)]"
                >
                  <div class="truncate text-[11px] font-medium text-[var(--text-main)]">
                    {item.label}
                  </div>
                  <div class="text-[9.5px] text-[var(--text-muted)]">
                    Click to restore · {item.savedAt}
                  </div>
                </button>
                <button
                  type="button"
                  title="Delete snapshot"
                  onclick={() => store.deleteMemory(item.id)}
                  class="cursor-pointer rounded px-1.5 py-1 text-[10px] text-[var(--text-muted)] hover:bg-[var(--accent-red)]/20 hover:text-[#f08c8e]"
                >
                  ✕
                </button>
              </div>
            {/each}
          {/if}
        </div>
      </div>
    {/if}
  </div>

  <RustEditor
    bind:this={editorRef}
    {missionKey}
    value={store.code}
    starterCode={store.current?.starter_code ?? ""}
    diagnostics={store.result?.diagnostics ?? []}
    onChange={(next) => store.updateCode(next)}
    onRun={() => store.run()}
    onFormatError={showFormatError}
    onHistoryChange={(u, r) => {
      canUndo = u;
      canRedo = r;
    }}
  />

  <div class="shrink-0 border-t border-[var(--border)] bg-[var(--bg-panel)]">
    <button
      type="button"
      onclick={() => (outputOpen = !outputOpen)}
      class="flex w-full cursor-pointer items-center justify-between px-3 py-2 text-[11px] font-semibold text-[var(--text-muted)] hover:text-[var(--text-main)]"
    >
      <span class="flex items-center gap-2">
        <span>Output</span>
        {#if store.result && !store.running}
          <span
            class={[
              "rounded px-1.5 py-0.5 text-[10px]",
              store.result.all_passed
                ? "bg-[var(--bg-ok)] text-[var(--accent-ok)]"
                : "bg-[var(--accent-red)]/15 text-[#f08c8e]",
            ]}
          >
            {#if !store.result.compiled}
              BUILD ERROR
            {:else}
              {passedCount}/{store.result.audits.length} PASSED · {(store.result.elapsed_ms / 1000).toFixed(2)}s
            {/if}
          </span>
        {/if}
      </span>
      <span>{outputOpen ? "▾" : "▸"}</span>
    </button>

    {#if outputOpen}
      <div class="h-44 overflow-y-auto border-t border-[var(--border-soft)] bg-[var(--bg-editor)] p-3 text-[11px] leading-relaxed">
        {#if store.running}
          <span class="text-[var(--accent-gold)]">Compiling & running mission tests...</span>
        {:else if store.result}
          {#if !store.result.compiled}
            <div class="mb-1.5 font-semibold text-[#f08c8e]">Compiler Error</div>
            <pre class="whitespace-pre-wrap text-[#e8a3a6]">{store.result.stderr}</pre>
          {:else}
            <div class="flex flex-col gap-0.5">
              {#each store.result.audits as audit (audit.name)}
                <div class={audit.passed ? "text-[var(--accent-ok)]" : "text-[#f08c8e]"}>
                  {audit.passed ? "✓" : "✗"} test {audit.name} ... {audit.passed ? "ok" : "FAILED"}
                </div>
              {/each}
            </div>

            {#if store.result.failure_details}
              <pre
                class="mt-2.5 whitespace-pre-wrap rounded border border-[var(--accent-red)]/30 bg-[#1f1013] p-2 text-[10.5px] text-[#f0b4b6]"
              >{store.result.failure_details}</pre>
            {/if}

            <div
              class={[
                "mt-2 font-semibold",
                store.result.all_passed ? "text-[var(--accent-ok)]" : "text-[#f08c8e]",
              ]}
            >
              {store.result.all_passed
                ? `Success: All ${store.result.audits.length} tests passed`
                : `${store.result.audits.length - passedCount} test(s) failed`}
            </div>
          {/if}
        {:else}
          <span class="text-[var(--text-muted)]">Press Ctrl + Enter or click Run Mission to run tests.</span>
        {/if}
      </div>
    {/if}
  </div>
</section>
