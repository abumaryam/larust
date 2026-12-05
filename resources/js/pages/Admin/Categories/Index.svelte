<script lang="ts">
    import { page, router, useForm } from '@inertiajs/svelte';

    import AdminLayout from '../../../layouts/AdminLayout.svelte';

    interface Category {
        id: number;
        category_name: string;
    }

    interface Props {
        categories: Category[];
    }

    let { categories }: Props = $props();

    const createForm = useForm({
        category_name: '',
    });

    const editForm = useForm({
        category_name: '',
    });

    let editingId: number | null = $state(null);
    let deletingCategory: Category | null = $state(null);
    let deleting = $state(false);

    let status = $derived(typeof page.props.status === 'string' ? page.props.status : null);

    function handleCreate(event: SubmitEvent) {
        event.preventDefault();
        createForm.post('/admin/categories', {
            preserveScroll: true,
            onSuccess: () => createForm.reset(),
        });
    }

    function startEdit(category: Category) {
        editingId = category.id;
        editForm.clearErrors();
        editForm.category_name = category.category_name;
    }

    function cancelEdit() {
        editingId = null;
        editForm.resetAndClearErrors();
    }

    function saveEdit() {
        if (editingId === null) return;

        editForm.put(`/admin/categories/${editingId}`, {
            preserveScroll: true,
            onSuccess: () => {
                editingId = null;
                editForm.reset();
            },
        });
    }

    function handleUpdate(event: SubmitEvent) {
        event.preventDefault();
        saveEdit();
    }

    function confirmDelete(category: Category) {
        deletingCategory = category;
    }

    function cancelDelete() {
        if (deleting) return;
        deletingCategory = null;
    }

    function handleDelete() {
        if (!deletingCategory) return;

        deleting = true;
        router.delete(`/admin/categories/${deletingCategory.id}`, {
            preserveScroll: true,
            onFinish: () => {
                deleting = false;
                deletingCategory = null;
            },
        });
    }
</script>

<AdminLayout title="Category">
    <div class="mx-auto max-w-4xl space-y-6">
        <!-- Header -->
        <div class="flex flex-col gap-1">
            <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">Category</h1>
            <p class="text-sm text-zinc-600">Tambah, ubah, dan hapus data kategori.</p>
        </div>

        <!-- Flash Status -->
        {#if status}
            <div class="rounded-xl border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm font-medium text-emerald-800">
                {status}
            </div>
        {/if}

        <!-- Create Form -->
        <section class="rounded-xl border border-zinc-200 bg-white p-6">
            <h2 class="text-sm font-semibold text-zinc-900">Tambah Kategori Baru</h2>
            <form onsubmit={handleCreate} class="mt-4 flex flex-col gap-3 sm:flex-row sm:items-start">
                <div class="flex-1">
                    <label for="new-category-name" class="sr-only">Nama Kategori</label>
                    <input
                        id="new-category-name"
                        name="category_name"
                        type="text"
                        required
                        maxlength="255"
                        bind:value={createForm.category_name}
                        placeholder="Masukkan nama kategori..."
                        aria-invalid={Boolean(createForm.errors.category_name)}
                        class="w-full rounded-lg border border-zinc-300 px-3.5 py-2 text-sm outline-none transition focus:border-[#3F2159] focus:ring-2 focus:ring-[#3F2159]/20"
                    />
                    {#if createForm.errors.category_name}
                        <p class="mt-1.5 text-xs font-medium text-red-600">{createForm.errors.category_name}</p>
                    {/if}
                </div>

                <button
                    type="submit"
                    disabled={createForm.processing}
                    class="inline-flex shrink-0 cursor-pointer items-center justify-center rounded-lg bg-[#3F2159] px-5 py-2 text-sm font-semibold text-white transition hover:bg-[#4e2a6e] disabled:cursor-not-allowed disabled:opacity-60"
                >
                    {createForm.processing ? 'Menyimpan...' : 'Tambah'}
                </button>
            </form>
        </section>

        <!-- Categories Table -->
        <section class="overflow-hidden rounded-xl border border-zinc-200 bg-white">
            <div class="flex items-center justify-between border-b border-zinc-200 px-6 py-4">
                <h2 class="text-sm font-semibold text-zinc-900">Daftar Kategori</h2>
                <span class="rounded-full bg-zinc-100 px-2.5 py-0.5 text-xs font-medium text-zinc-600">
                    {categories.length} total
                </span>
            </div>

            {#if categories.length === 0}
                <div class="px-6 py-12 text-center text-sm text-zinc-500">
                    Belum ada kategori. Tambahkan kategori pertama Anda di atas.
                </div>
            {:else}
                <div class="overflow-x-auto">
                    <table class="w-full border-collapse text-left text-sm">
                        <thead>
                            <tr class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold uppercase tracking-wide text-zinc-500">
                                <th class="w-20 px-6 py-3">ID</th>
                                <th class="px-6 py-3">Nama Kategori</th>
                                <th class="w-44 px-6 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-zinc-100">
                            {#each categories as category (category.id)}
                                <tr class="hover:bg-zinc-50/70">
                                    <td class="px-6 py-3.5 font-mono text-xs text-zinc-500">#{category.id}</td>
                                    <td class="px-6 py-3.5 font-medium text-zinc-900">
                                        {#if editingId === category.id}
                                            <form onsubmit={handleUpdate} class="space-y-1.5">
                                                <input
                                                    type="text"
                                                    name="category_name"
                                                    required
                                                    maxlength="255"
                                                    bind:value={editForm.category_name}
                                                    aria-label="Edit nama kategori"
                                                    aria-invalid={Boolean(editForm.errors.category_name)}
                                                    class="w-full rounded-lg border border-zinc-300 px-3 py-1.5 text-sm outline-none transition focus:border-[#3F2159] focus:ring-2 focus:ring-[#3F2159]/20"
                                                />
                                                {#if editForm.errors.category_name}
                                                    <p class="text-xs font-medium text-red-600">
                                                        {editForm.errors.category_name}
                                                    </p>
                                                {/if}
                                            </form>
                                        {:else}
                                            {category.category_name}
                                        {/if}
                                    </td>
                                    <td class="px-6 py-3.5 text-right">
                                        {#if editingId === category.id}
                                            <div class="inline-flex items-center gap-2">
                                                <button
                                                    type="button"
                                                    disabled={editForm.processing}
                                                    onclick={saveEdit}
                                                    class="cursor-pointer rounded-md bg-[#3F2159] px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-[#4e2a6e] disabled:opacity-60"
                                                >
                                                    Simpan
                                                </button>
                                                <button
                                                    type="button"
                                                    onclick={cancelEdit}
                                                    class="cursor-pointer rounded-md border border-zinc-200 px-3 py-1.5 text-xs font-medium text-zinc-600 transition hover:bg-zinc-100"
                                                >
                                                    Batal
                                                </button>
                                            </div>
                                        {:else}
                                            <div class="inline-flex items-center gap-2">
                                                <button
                                                    type="button"
                                                    onclick={() => startEdit(category)}
                                                    class="cursor-pointer rounded-md border border-zinc-200 px-3 py-1.5 text-xs font-medium text-zinc-700 transition hover:bg-zinc-100"
                                                >
                                                    Edit
                                                </button>
                                                <button
                                                    type="button"
                                                    onclick={() => confirmDelete(category)}
                                                    class="cursor-pointer rounded-md border border-red-200 px-3 py-1.5 text-xs font-medium text-red-600 transition hover:bg-red-50"
                                                >
                                                    Hapus
                                                </button>
                                            </div>
                                        {/if}
                                    </td>
                                </tr>
                            {/each}
                        </tbody>
                    </table>
                </div>
            {/if}
        </section>
    </div>

    <!-- Delete Confirmation Modal -->
    {#if deletingCategory}
        <div
            role="dialog"
            aria-modal="true"
            aria-labelledby="delete-modal-title"
            class="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/50 p-4 backdrop-blur-[1px]"
        >
            <div class="w-full max-w-sm rounded-2xl border border-zinc-200 bg-white p-6 shadow-xl">
                <h3 id="delete-modal-title" class="text-base font-semibold text-zinc-900">Hapus Kategori?</h3>
                <p class="mt-2 text-sm text-zinc-600">
                    Kategori <span class="font-semibold text-zinc-900">{deletingCategory.category_name}</span> akan
                    dihapus secara permanen.
                </p>
                <div class="mt-6 flex items-center justify-end gap-2">
                    <button
                        type="button"
                        disabled={deleting}
                        onclick={cancelDelete}
                        class="cursor-pointer rounded-lg border border-zinc-200 px-4 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-100 disabled:opacity-60"
                    >
                        Batal
                    </button>
                    <button
                        type="button"
                        disabled={deleting}
                        onclick={handleDelete}
                        class="cursor-pointer rounded-lg bg-red-600 px-4 py-2 text-sm font-semibold text-white transition hover:bg-red-700 disabled:opacity-60"
                    >
                        {deleting ? 'Menghapus...' : 'Hapus'}
                    </button>
                </div>
            </div>
        </div>
    {/if}
</AdminLayout>
