<script lang="ts">
    import { Link } from '@inertiajs/svelte';

    import laravel from '../../images/laravel.svg';
    import sky from '../../images/sky.webp';

    interface Props {
        laravelVersion: string;
    }

    const docs = 'https://laravel.com/rust/docs';

    let { laravelVersion }: Props = $props();
    let canvas: HTMLCanvasElement | undefined = $state();
    let rendering = $state(false);

    const highlights = [
        {
            title: 'Laravel for Rust',
            description: 'Kecepatan dan keamanan memori Rust dengan ergonomi pengembangan khas Laravel.',
            badge: 'Backend',
        },
        {
            title: 'Svelte 5 & Inertia',
            description: 'Antarmuka reaktif modern berbasis runes tanpa kompleksitas API terpisah.',
            badge: 'Frontend',
        },
        {
            title: 'Struktur MVC Rapi',
            description: 'Pemisahan Model, Handler, dan View yang bersih, teruji, dan mudah dikembangkan.',
            badge: 'Arsitektur',
        },
    ];

    $effect(() => {
        const element = canvas;
        if (!element) return;

        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => {
                if (cancelled) return;
                return renderTerrain(element);
            })
            .then((dispose) => {
                if (!dispose) return;
                if (cancelled) return dispose();
                stop = dispose;
                rendering = true;
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    });
</script>

<div class="relative flex min-h-screen flex-col overflow-hidden bg-[#180c24] text-white">
    <!-- Ambient background layers -->
    {#if !rendering}
        <div
            class="pointer-events-none absolute inset-0 bg-cover bg-top bg-no-repeat opacity-15 mix-blend-luminosity"
            style:background-image={`url(${sky})`}
        ></div>
    {/if}
    <canvas
        bind:this={canvas}
        aria-hidden="true"
        class="pointer-events-none absolute inset-0 size-full opacity-25 mix-blend-screen"
    ></canvas>

    <div
        aria-hidden="true"
        class="pointer-events-none absolute -top-40 left-1/2 h-[34rem] w-[56rem] -translate-x-1/2 rounded-full bg-[#6d3b99]/35 blur-3xl"
    ></div>
    <div
        aria-hidden="true"
        class="pointer-events-none absolute -bottom-32 right-0 h-80 w-80 rounded-full bg-fuchsia-500/15 blur-3xl"
    ></div>

    <!-- Top Navigation -->
    <header class="relative z-10 mx-auto flex w-full max-w-6xl items-center justify-between px-6 py-6">
        <Link href="/" class="flex items-center gap-3">
            <span
                class="flex size-9 items-center justify-center rounded-xl border border-white/15 bg-[#3F2159] text-sm font-semibold text-white shadow-lg shadow-black/25"
            >
                L
            </span>
            <span class="text-sm font-semibold tracking-tight text-white">Larust KuliahPakDian</span>
        </Link>

        <nav class="flex items-center gap-3">
            <a
                href={docs}
                target="_blank"
                rel="noopener noreferrer"
                class="rounded-lg px-3.5 py-2 text-sm font-medium text-white/75 transition hover:bg-white/10 hover:text-white"
            >
                Dokumentasi
            </a>
            <Link
                href="/login"
                class="inline-flex items-center gap-2 rounded-lg border border-white/15 bg-white/10 px-4 py-2 text-sm font-medium text-white backdrop-blur-md transition hover:bg-white/20"
            >
                <span>Login</span>
                <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                    <path stroke-linecap="round" stroke-linejoin="round" d="M13.5 4.5 21 12m0 0-7.5 7.5M21 12H3" />
                </svg>
            </Link>
        </nav>
    </header>

    <!-- Hero Section -->
    <main class="relative z-10 mx-auto flex w-full max-w-5xl flex-1 flex-col items-center justify-center px-6 py-12 text-center">
        <div
            class="inline-flex items-center gap-2 rounded-full border border-white/15 bg-white/10 px-4 py-1.5 text-xs font-medium tracking-wide text-purple-100 backdrop-blur-md"
        >
            <span class="size-2 rounded-full bg-emerald-400"></span>
            <span>Laravel for Rust v{laravelVersion} · Svelte 5</span>
        </div>

        <h1
            class="mt-8 max-w-4xl font-serif text-4xl leading-tight font-normal tracking-tight text-white sm:text-6xl"
        >
            Selamat Datang di
            <span class="bg-gradient-to-r from-purple-200 via-fuchsia-200 to-amber-200 bg-clip-text text-transparent">
                Larust KuliahPakDian
            </span>
        </h1>

        <p class="mt-6 max-w-2xl text-base leading-relaxed text-purple-100/80 sm:text-lg">
            Platform pembelajaran dan pengembangan aplikasi web modern yang memadukan performa Rust, arsitektur MVC
            Laravel, dan antarmuka reaktif Svelte.
        </p>

        <!-- Primary CTA -->
        <div class="mt-10 flex flex-wrap items-center justify-center gap-4">
            <Link
                href="/login"
                class="inline-flex items-center gap-2.5 rounded-xl bg-white px-7 py-3.5 text-sm font-semibold text-[#3F2159] shadow-xl shadow-black/25 transition hover:-translate-y-0.5 hover:bg-purple-50"
            >
                <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        d="M15.75 9V5.25A2.25 2.25 0 0 0 13.5 3h-6a2.25 2.25 0 0 0-2.25 2.25v13.5A2.25 2.25 0 0 0 7.5 21h6a2.25 2.25 0 0 0 2.25-2.25V15M12 9l-3 3m0 0 3 3m-3-3h12.75"
                    />
                </svg>
                <span>Masuk ke Halaman Login</span>
            </Link>

            <Link
                href="/admin"
                class="inline-flex items-center gap-2 rounded-xl border border-white/20 bg-[#3F2159]/80 px-6 py-3.5 text-sm font-medium text-white backdrop-blur-md transition hover:-translate-y-0.5 hover:bg-[#3F2159]"
            >
                <span>Lihat Admin Panel</span>
            </Link>
        </div>

        <!-- Feature Highlights -->
        <section class="mt-16 grid w-full gap-4 text-left sm:grid-cols-3">
            {#each highlights as item (item.title)}
                <div
                    class="rounded-2xl border border-white/10 bg-white/[0.06] p-5 backdrop-blur-md transition hover:border-white/20 hover:bg-white/[0.09]"
                >
                    <span
                        class="inline-block rounded-md bg-[#3F2159] px-2.5 py-1 text-[11px] font-medium text-purple-100"
                    >
                        {item.badge}
                    </span>
                    <h2 class="mt-3 text-base font-semibold text-white">{item.title}</h2>
                    <p class="mt-1.5 text-sm leading-relaxed text-purple-100/75">{item.description}</p>
                </div>
            {/each}
        </section>
    </main>

    <!-- Footer -->
    <footer class="relative z-10 mx-auto flex w-full max-w-6xl items-center justify-center gap-4 px-6 py-6 text-xs text-purple-200/60">
        <img
            src={laravel}
            alt="Laravel"
            title={`Laravel for Rust v${laravelVersion}`}
            class="h-5 w-auto opacity-80 brightness-0 invert"
        />
        <span>·</span>
        <span>Larust KuliahPakDian</span>
    </footer>
</div>
