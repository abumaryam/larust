<script lang="ts">
    import DOMPurify from 'dompurify';

    interface Props {
        value?: string;
        id?: string;
        placeholder?: string;
        invalid?: boolean;
    }

    let { value = $bindable(''), id = 'content', placeholder = 'Tulis konten artikel di sini...', invalid = false }: Props = $props();

    let editorEl: HTMLDivElement | undefined = $state();
    let linkPopoverOpen = $state(false);
    let linkUrl = $state('');
    let lastSyncedValue = '';

    function setEditorContent(html: string) {
        if (!editorEl || typeof DOMParser === 'undefined') return;
        const clean = DOMPurify.sanitize(html);
        const doc = new DOMParser().parseFromString(clean, 'text/html');
        editorEl.replaceChildren(...Array.from(doc.body.childNodes));
        lastSyncedValue = clean;
    }

    $effect(() => {
        if (!editorEl) return;
        const incoming = value ?? '';
        if (incoming !== lastSyncedValue) {
            setEditorContent(incoming);
        }
    });

    function syncFromEditor() {
        if (!editorEl) return;
        const textOnly = editorEl.textContent?.trim() ?? '';
        const sanitized = textOnly.length === 0 ? '' : DOMPurify.sanitize(editorEl.innerHTML);
        lastSyncedValue = sanitized;
        value = sanitized;
    }

    function runCommand(command: string, commandValue?: string) {
        if (!editorEl) return;
        editorEl.focus();
        document.execCommand(command, false, commandValue);
        syncFromEditor();
    }

    function openLinkPopover() {
        linkUrl = 'https://';
        linkPopoverOpen = true;
    }

    function applyLink(event: SubmitEvent) {
        event.preventDefault();
        const trimmed = linkUrl.trim();
        if (trimmed && /^https?:\/\//i.test(trimmed)) {
            runCommand('createLink', trimmed);
        }
        linkPopoverOpen = false;
        linkUrl = '';
    }
</script>

<div
    class={[
        'overflow-hidden rounded-xl border bg-white transition focus-within:ring-2',
        invalid
            ? 'border-red-300 focus-within:border-red-500 focus-within:ring-red-500/20'
            : 'border-zinc-300 focus-within:border-[#3F2159] focus-within:ring-[#3F2159]/20',
    ]}
>
    <!-- Toolbar -->
    <div
        role="toolbar"
        aria-label="Formatting toolbar"
        class="flex flex-wrap items-center gap-1 border-b border-zinc-200 bg-zinc-50 px-2.5 py-2"
    >
        <button
            type="button"
            title="Bold"
            onclick={() => runCommand('bold')}
            class="cursor-pointer rounded-md px-2.5 py-1 text-xs font-bold text-zinc-700 hover:bg-zinc-200/70"
        >
            B
        </button>
        <button
            type="button"
            title="Italic"
            onclick={() => runCommand('italic')}
            class="cursor-pointer rounded-md px-2.5 py-1 text-xs italic text-zinc-700 hover:bg-zinc-200/70"
        >
            I
        </button>
        <button
            type="button"
            title="Underline"
            onclick={() => runCommand('underline')}
            class="cursor-pointer rounded-md px-2.5 py-1 text-xs underline text-zinc-700 hover:bg-zinc-200/70"
        >
            U
        </button>
        <button
            type="button"
            title="Strikethrough"
            onclick={() => runCommand('strikeThrough')}
            class="cursor-pointer rounded-md px-2.5 py-1 text-xs line-through text-zinc-700 hover:bg-zinc-200/70"
        >
            S
        </button>

        <span class="mx-1 h-4 w-px bg-zinc-300"></span>

        <button
            type="button"
            title="Heading 2"
            onclick={() => runCommand('formatBlock', 'h2')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-semibold text-zinc-700 hover:bg-zinc-200/70"
        >
            H2
        </button>
        <button
            type="button"
            title="Heading 3"
            onclick={() => runCommand('formatBlock', 'h3')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-semibold text-zinc-700 hover:bg-zinc-200/70"
        >
            H3
        </button>
        <button
            type="button"
            title="Paragraph"
            onclick={() => runCommand('formatBlock', 'p')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-700 hover:bg-zinc-200/70"
        >
            P
        </button>

        <span class="mx-1 h-4 w-px bg-zinc-300"></span>

        <button
            type="button"
            title="Bullet List"
            onclick={() => runCommand('insertUnorderedList')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-700 hover:bg-zinc-200/70"
        >
            • List
        </button>
        <button
            type="button"
            title="Numbered List"
            onclick={() => runCommand('insertOrderedList')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-700 hover:bg-zinc-200/70"
        >
            1. List
        </button>
        <button
            type="button"
            title="Quote"
            onclick={() => runCommand('formatBlock', 'blockquote')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-700 hover:bg-zinc-200/70"
        >
            “Quote”
        </button>
        <button
            type="button"
            title="Insert Link"
            onclick={openLinkPopover}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-700 hover:bg-zinc-200/70"
        >
            Link
        </button>

        <span class="mx-1 h-4 w-px bg-zinc-300"></span>

        <button
            type="button"
            title="Undo"
            onclick={() => runCommand('undo')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-600 hover:bg-zinc-200/70"
        >
            Undo
        </button>
        <button
            type="button"
            title="Redo"
            onclick={() => runCommand('redo')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-600 hover:bg-zinc-200/70"
        >
            Redo
        </button>
        <button
            type="button"
            title="Clear Formatting"
            onclick={() => runCommand('removeFormat')}
            class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-zinc-600 hover:bg-zinc-200/70"
        >
            Clear
        </button>
    </div>

    <!-- Inline Link Input -->
    {#if linkPopoverOpen}
        <form
            onsubmit={applyLink}
            class="flex items-center gap-2 border-b border-zinc-200 bg-zinc-50/70 px-3 py-2 text-xs"
        >
            <input
                type="url"
                bind:value={linkUrl}
                placeholder="https://example.com"
                required
                class="flex-1 rounded-md border border-zinc-300 bg-white px-2.5 py-1 text-xs outline-none focus:border-[#3F2159]"
            />
            <button
                type="submit"
                class="cursor-pointer rounded-md bg-[#3F2159] px-3 py-1 font-medium text-white hover:bg-[#4e2a6e]"
            >
                Sisipkan
            </button>
            <button
                type="button"
                onclick={() => (linkPopoverOpen = false)}
                class="cursor-pointer rounded-md border border-zinc-200 bg-white px-2.5 py-1 text-zinc-600 hover:bg-zinc-100"
            >
                Batal
            </button>
        </form>
    {/if}

    <!-- Editable Area -->
    <div
        bind:this={editorEl}
        {id}
        role="textbox"
        aria-multiline="true"
        aria-invalid={invalid}
        tabindex="0"
        contenteditable="true"
        data-placeholder={placeholder}
        oninput={syncFromEditor}
        onblur={syncFromEditor}
        class="wysiwyg-editor min-h-60 w-full px-4 py-3 text-sm leading-relaxed text-zinc-900 outline-none"
    ></div>
</div>

<style>
    .wysiwyg-editor:empty::before {
        content: attr(data-placeholder);
        color: #a1a1aa;
        pointer-events: none;
    }

    .wysiwyg-editor :global(h2) {
        font-size: 1.25rem;
        font-weight: 600;
        margin: 0.75rem 0 0.5rem;
    }

    .wysiwyg-editor :global(h3) {
        font-size: 1.05rem;
        font-weight: 600;
        margin: 0.65rem 0 0.4rem;
    }

    .wysiwyg-editor :global(p) {
        margin: 0.4rem 0;
    }

    .wysiwyg-editor :global(ul) {
        list-style-type: disc;
        padding-left: 1.5rem;
        margin: 0.5rem 0;
    }

    .wysiwyg-editor :global(ol) {
        list-style-type: decimal;
        padding-left: 1.5rem;
        margin: 0.5rem 0;
    }

    .wysiwyg-editor :global(blockquote) {
        border-left: 3px solid #3f2159;
        padding-left: 0.875rem;
        margin: 0.65rem 0;
        color: #52525b;
        font-style: italic;
    }

    .wysiwyg-editor :global(a) {
        color: #3f2159;
        text-decoration: underline;
    }
</style>
