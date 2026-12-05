<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';

    import RichTextEditor from '../../../components/RichTextEditor.svelte';
    import AdminLayout from '../../../layouts/AdminLayout.svelte';

    interface Category {
        id: number;
        category_name: string;
    }

    interface Props {
        categories: Category[];
    }

    let { categories }: Props = $props();

    const form = useForm({
        title: '',
        category_id: '' as number | '',
        content: '',
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/admin/posts');
    }
</script>

<AdminLayout title="Buat Post">
    <div class="mx-auto max-w-4xl space-y-6">
        <div class="flex items-center justify-between gap-4">
            <div>
                <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">Buat Post Baru</h1>
                <p class="mt-1 text-sm text-zinc-600">Tulis artikel baru menggunakan editor WYSIWYG.</p>
            </div>

            <Link
                href="/admin/posts"
                class="rounded-lg border border-zinc-200 bg-white px-4 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-50"
            >
                ← Kembali
            </Link>
        </div>

        {#if categories.length === 0}
            <div class="rounded-xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-800">
                Belum ada kategori tersedia. Silakan
                <Link href="/admin/categories" class="font-semibold underline">tambahkan kategori terlebih dahulu</Link>
                sebelum membuat post.
            </div>
        {/if}

        <form onsubmit={submit} class="space-y-5 rounded-xl border border-zinc-200 bg-white p-6">
            <div>
                <label for="title" class="block text-sm font-medium text-zinc-700">Judul</label>
                <input
                    id="title"
                    name="title"
                    type="text"
                    required
                    maxlength="255"
                    bind:value={form.title}
                    placeholder="Masukkan judul post..."
                    aria-invalid={Boolean(form.errors.title)}
                    class="mt-1.5 w-full rounded-lg border border-zinc-300 px-3.5 py-2.5 text-sm outline-none transition focus:border-[#3F2159] focus:ring-2 focus:ring-[#3F2159]/20"
                />
                {#if form.errors.title}
                    <p class="mt-1.5 text-xs font-medium text-red-600">{form.errors.title}</p>
                {/if}
            </div>

            <div>
                <label for="category_id" class="block text-sm font-medium text-zinc-700">Kategori</label>
                <select
                    id="category_id"
                    name="category_id"
                    required
                    bind:value={form.category_id}
                    aria-invalid={Boolean(form.errors.category_id)}
                    class="mt-1.5 w-full rounded-lg border border-zinc-300 bg-white px-3.5 py-2.5 text-sm outline-none transition focus:border-[#3F2159] focus:ring-2 focus:ring-[#3F2159]/20"
                >
                    <option value="" disabled>Pilih kategori...</option>
                    {#each categories as category (category.id)}
                        <option value={category.id}>{category.category_name}</option>
                    {/each}
                </select>
                {#if form.errors.category_id}
                    <p class="mt-1.5 text-xs font-medium text-red-600">{form.errors.category_id}</p>
                {/if}
            </div>

            <div>
                <label for="content" class="mb-1.5 block text-sm font-medium text-zinc-700">Konten</label>
                <RichTextEditor
                    id="content"
                    bind:value={form.content}
                    invalid={Boolean(form.errors.content)}
                    placeholder="Tulis isi artikel di sini..."
                />
                {#if form.errors.content}
                    <p class="mt-1.5 text-xs font-medium text-red-600">{form.errors.content}</p>
                {/if}
            </div>

            <div class="flex items-center justify-end gap-3 border-t border-zinc-100 pt-4">
                <Link
                    href="/admin/posts"
                    class="rounded-lg border border-zinc-200 px-4 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100"
                >
                    Batal
                </Link>
                <button
                    type="submit"
                    disabled={form.processing || categories.length === 0}
                    class="cursor-pointer rounded-lg bg-[#3F2159] px-5 py-2 text-sm font-semibold text-white transition hover:bg-[#4e2a6e] disabled:cursor-not-allowed disabled:opacity-60"
                >
                    {form.processing ? 'Menyimpan...' : 'Simpan Post'}
                </button>
            </div>
        </form>
    </div>
</AdminLayout>
