<script lang="ts">
    import { Link, page, router } from '@inertiajs/svelte';

    import AdminLayout from '../../../layouts/AdminLayout.svelte';

    interface Category {
        id: number;
        category_name: string;
    }

    interface Post {
        id: number;
        category_id: number;
        title: string;
        content: string;
        category?: Category;
    }

    interface Props {
        posts: Post[];
    }

    let { posts }: Props = $props();

    let deletingPost: Post | null = $state(null);
    let deleting = $state(false);

    let status = $derived(typeof page.props.status === 'string' ? page.props.status : null);

    function excerpt(html: string, maxLength = 100): string {
        const plain = html
            .replace(/<[^>]*>/g, ' ')
            .replace(/\s+/g, ' ')
            .trim();
        if (plain.length <= maxLength) return plain;
        return `${plain.slice(0, maxLength).trimEnd()}…`;
    }

    function confirmDelete(post: Post) {
        deletingPost = post;
    }

    function cancelDelete() {
        if (deleting) return;
        deletingPost = null;
    }

    function handleDelete() {
        if (!deletingPost) return;

        deleting = true;
        router.delete(`/admin/posts/${deletingPost.id}`, {
            preserveScroll: true,
            onFinish: () => {
                deleting = false;
                deletingPost = null;
            },
        });
    }
</script>

<AdminLayout title="Post">
    <div class="mx-auto max-w-5xl space-y-6">
        <!-- Header -->
        <div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
            <div>
                <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">Post</h1>
                <p class="mt-1 text-sm text-zinc-600">Kelola artikel blog beserta kategorinya.</p>
            </div>

            <Link
                href="/admin/posts/create"
                class="inline-flex items-center justify-center gap-2 rounded-lg bg-[#3F2159] px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-[#4e2a6e]"
            >
                <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path stroke-linecap="round" stroke-linejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
                </svg>
                <span>Buat Post</span>
            </Link>
        </div>

        <!-- Flash Status -->
        {#if status}
            <div class="rounded-xl border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm font-medium text-emerald-800">
                {status}
            </div>
        {/if}

        <!-- Posts Table -->
        <section class="overflow-hidden rounded-xl border border-zinc-200 bg-white">
            <div class="flex items-center justify-between border-b border-zinc-200 px-6 py-4">
                <h2 class="text-sm font-semibold text-zinc-900">Daftar Post</h2>
                <span class="rounded-full bg-zinc-100 px-2.5 py-0.5 text-xs font-medium text-zinc-600">
                    {posts.length} total
                </span>
            </div>

            {#if posts.length === 0}
                <div class="px-6 py-12 text-center text-sm text-zinc-500">
                    Belum ada post. Klik tombol <span class="font-medium text-zinc-800">Buat Post</span> untuk menulis
                    artikel pertama Anda.
                </div>
            {:else}
                <div class="overflow-x-auto">
                    <table class="w-full border-collapse text-left text-sm">
                        <thead>
                            <tr class="border-b border-zinc-200 bg-zinc-50 text-xs font-semibold uppercase tracking-wide text-zinc-500">
                                <th class="w-16 px-6 py-3">ID</th>
                                <th class="px-6 py-3">Judul & Ringkasan</th>
                                <th class="w-44 px-6 py-3">Kategori</th>
                                <th class="w-40 px-6 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-zinc-100">
                            {#each posts as post (post.id)}
                                <tr class="hover:bg-zinc-50/70">
                                    <td class="px-6 py-3.5 align-top font-mono text-xs text-zinc-500">#{post.id}</td>
                                    <td class="px-6 py-3.5 align-top">
                                        <p class="font-medium text-zinc-900">{post.title}</p>
                                        <p class="mt-0.5 text-xs text-zinc-500">{excerpt(post.content)}</p>
                                    </td>
                                    <td class="px-6 py-3.5 align-top">
                                        <span
                                            class="inline-flex rounded-full bg-[#3F2159]/10 px-2.5 py-0.5 text-xs font-medium text-[#3F2159]"
                                        >
                                            {post.category?.category_name ?? `#${post.category_id}`}
                                        </span>
                                    </td>
                                    <td class="px-6 py-3.5 text-right align-top">
                                        <div class="inline-flex items-center gap-2">
                                            <Link
                                                href={`/admin/posts/${post.id}/edit`}
                                                class="rounded-md border border-zinc-200 px-3 py-1.5 text-xs font-medium text-zinc-700 transition hover:bg-zinc-100"
                                            >
                                                Edit
                                            </Link>
                                            <button
                                                type="button"
                                                onclick={() => confirmDelete(post)}
                                                class="cursor-pointer rounded-md border border-red-200 px-3 py-1.5 text-xs font-medium text-red-600 transition hover:bg-red-50"
                                            >
                                                Hapus
                                            </button>
                                        </div>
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
    {#if deletingPost}
        <div
            role="dialog"
            aria-modal="true"
            aria-labelledby="delete-post-modal-title"
            class="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/50 p-4 backdrop-blur-[1px]"
        >
            <div class="w-full max-w-sm rounded-2xl border border-zinc-200 bg-white p-6 shadow-xl">
                <h3 id="delete-post-modal-title" class="text-base font-semibold text-zinc-900">Hapus Post?</h3>
                <p class="mt-2 text-sm text-zinc-600">
                    Post <span class="font-semibold text-zinc-900">{deletingPost.title}</span> akan dihapus secara
                    permanen.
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
