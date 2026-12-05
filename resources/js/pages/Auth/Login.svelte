<script lang="ts">
    import { Link, page, useForm } from '@inertiajs/svelte';

    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    let status = $derived(typeof page.props.status === 'string' ? page.props.status : null);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/login', {
            onFinish: () => form.reset('password'),
        });
    }
</script>

<div class="flex min-h-screen items-center justify-center bg-zinc-50 px-6 py-12 text-zinc-900">
    <div class="w-full max-w-md rounded-2xl border border-zinc-200 bg-white p-8 shadow-sm">
        <div class="flex items-center gap-3">
            <span
                class="flex size-10 items-center justify-center rounded-xl bg-[#3F2159] text-base font-semibold text-white"
            >
                L
            </span>
            <div>
                <h1 class="text-xl font-semibold tracking-tight text-zinc-900">Login</h1>
                <p class="text-xs text-zinc-500">Larust KuliahPakDian</p>
            </div>
        </div>

        {#if status}
            <div class="mt-5 rounded-lg border border-emerald-200 bg-emerald-50 px-3.5 py-2.5 text-sm text-emerald-800">
                {status}
            </div>
        {/if}

        <form onsubmit={submit} class="mt-6 space-y-4">
            <div>
                <label for="email" class="block text-sm font-medium text-zinc-700">Email</label>
                <input
                    id="email"
                    name="email"
                    type="email"
                    autocomplete="username"
                    required
                    bind:value={form.email}
                    placeholder="nama@contoh.com"
                    aria-invalid={Boolean(form.errors.email)}
                    class="mt-1.5 w-full rounded-lg border border-zinc-300 px-3.5 py-2.5 text-sm outline-none transition focus:border-[#3F2159] focus:ring-2 focus:ring-[#3F2159]/20"
                />
                {#if form.errors.email}
                    <p class="mt-1.5 text-xs font-medium text-red-600">{form.errors.email}</p>
                {/if}
            </div>

            <div>
                <label for="password" class="block text-sm font-medium text-zinc-700">Password</label>
                <input
                    id="password"
                    name="password"
                    type="password"
                    autocomplete="current-password"
                    required
                    bind:value={form.password}
                    placeholder="••••••••"
                    aria-invalid={Boolean(form.errors.password)}
                    class="mt-1.5 w-full rounded-lg border border-zinc-300 px-3.5 py-2.5 text-sm outline-none transition focus:border-[#3F2159] focus:ring-2 focus:ring-[#3F2159]/20"
                />
                {#if form.errors.password}
                    <p class="mt-1.5 text-xs font-medium text-red-600">{form.errors.password}</p>
                {/if}
            </div>

            <label class="flex cursor-pointer items-center gap-2 text-sm text-zinc-600">
                <input
                    type="checkbox"
                    name="remember"
                    bind:checked={form.remember}
                    class="size-4 rounded border-zinc-300 accent-[#3F2159]"
                />
                <span>Ingat saya</span>
            </label>

            <button
                type="submit"
                disabled={form.processing}
                class="w-full cursor-pointer rounded-lg bg-[#3F2159] px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-[#4e2a6e] disabled:cursor-not-allowed disabled:opacity-60"
            >
                {form.processing ? 'Memproses...' : 'Masuk'}
            </button>
        </form>

        <div class="mt-6 border-t border-zinc-100 pt-4 text-xs text-zinc-500">
            <Link href="/" class="font-medium text-zinc-600 hover:text-zinc-900">← Kembali ke Welcome</Link>
        </div>
    </div>
</div>
