# Larust KuliahPakDian — Blog (Post & Category) dengan Laravel for Rust

Implementasi **Laravel for Rust** untuk membangun aplikasi **Blog** standar dengan table **Post** dan **Category** dengan arsitektur **MVC** yang rapi, performa tinggi khas Rust, dan antarmuka reaktif menggunakan **Svelte 5 + Inertia.js v3 + Tailwind CSS v4**.

Proyek ini dirancang sebagai fondasi sekaligus bahan pembelajaran membangun aplikasi web full-stack modern di ekosistem Rust dengan pengalaman pengembangan yang akrab bagi pengguna Laravel.

---

## Fitur Utama

- **Arsitektur MVC Modern**: Pemisahan jelas antara **Model** (`src/models/`), **Handler/Controller** (`src/http/handlers/`), **Routes** (`src/routes/`), dan **View Svelte** (`resources/js/pages/`).
- **Autentikasi & Proteksi Admin**:
  - Halaman login (`/login`) lengkap dengan validasi input, fitur *Ingat saya*, dan rate limiting (5 percobaan/menit).
  - Seluruh route grup `/admin` dilindungi middleware `Authenticate`.
  - Logout aman (`POST /logout`) dengan enkripsi dan pembersihan riwayat Inertia (`encrypt_history` + `clear_history`).
- **Master Template Admin**:
  - Layout admin (`AdminLayout.svelte`) dengan **sidebar toggle** (responsif desktop & mobile) berwarna `#3F2159`.
  - Navbar atas dengan dropdown **Username** di kanan atas berisi submenu **Profile** dan **Logout**.
  - Menu navigasi: **Dashboard**, **Category**, dan **Post**.
- **Manajemen Blog (Category & Post)**:
  - **Category**: Migration tabel `categories` (`id`, `category_name`), model `Category`, serta halaman CRUD lengkap (Create, Read, Update inline, Delete dengan modal konfirmasi).
  - **Post**: Struktur halaman admin dan arsitektur siap pakai untuk pengelolaan artikel blog berbasis kategori.
- **Database Migration Terkompilasi**: Migration ditulis dalam Rust (`database/migrations/`) dan terkompilasi langsung ke dalam binary aplikasi, termasuk akun admin default.
- **Testing Terintegrasi**: Feature test HTTP & Inertia menggunakan `#[laravel::test]`.

---

## Tech Stack

| Layer | Teknologi |
| --- | --- |
| Backend Framework | [Laravel for Rust](https://laravel.com/rust/docs) (`laravel-rust` 0.2) |
| Bahasa Backend | Rust (Edition 2024) |
| Frontend Framework | Svelte 5 + TypeScript |
| Bridge SPA | Inertia.js v3 (`@inertiajs/svelte`, `@inertiajs/vite`) |
| Styling | Tailwind CSS v4 |
| Build Tool | Vite Plus (`vp`) |
| Database | PostgreSQL |

---

## Struktur Direktori

```text
.
├── database/
│   ├── migrations/              # Migration schema & seeding default admin
│   └── seeders/                 # Database seeders
├── resources/
│   ├── css/app.css              # Entry point Tailwind CSS v4
│   ├── js/
│   │   ├── app.ts               # Entry point Inertia + Svelte 5
│   │   ├── layouts/             # Master template (AdminLayout.svelte)
│   │   └── pages/               # Halaman Svelte (Welcome, Auth, Admin, dll.)
│   └── views/app.html           # Root HTML template
├── src/
│   ├── app.rs                   # Konfigurasi aplikasi, auth, routing, middleware
│   ├── http/
│   │   ├── handlers/            # Controller / resource handlers
│   │   └── middleware/          # Middleware (termasuk HandleInertiaRequests)
│   ├── models/                  # Model database & factory (User, Category, dll.)
│   └── routes/                  # Definisi route (web.rs, api.rs, channels.rs)
└── tests/                       # Feature tests (auth, admin, categories, dll.)
```

---

## Prasyarat

Pastikan perangkat Anda sudah terpasang:

- **Rust** toolchain (`rustc` & `cargo`, disarankan versi terbaru / `rust-version >= 1.99`)
- **Node.js** `^22.18.0`, `^24.11.0`, atau `>=26.0.0` beserta `npm`
- **PostgreSQL** (berjalan lokal atau remote)

---

## Cara Instalasi

1. **Clone repository**
   ```bash
   git clone <url-repository>
   cd larust
   ```

2. **Siapkan file environment**
   ```bash
   cp .env.example .env
   ```
   Sesuaikan konfigurasi database pada `.env`, misalnya:
   ```ini
   APP_NAME="Larust KuliahPakDian"
   APP_ENV=local
   APP_DEBUG=true
   APP_URL=http://localhost:8000

   DB_CONNECTION=postgres
   DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/laravel
   ```

3. **Generate `APP_KEY`**
   ```bash
   cargo run -- key:generate
   ```

4. **Install dependensi frontend**
   ```bash
   npm install
   ```

5. **Jalankan database migration**
   ```bash
   cargo run -- migrate
   ```
   Migration akan membuat seluruh tabel (`users`, `sessions`, `cache`, `jobs`, `categories`) sekaligus menambahkan **akun admin default**:
   - **Email**: `admin@email.com`
   - **Password**: `password123`

---

## Cara Menjalankan (Development)

Jalankan server Rust, queue worker, dan Vite dev server secara bersamaan dengan satu perintah:

```bash
npm run dev
```

Atau jalankan masing-masing proses di terminal terpisah:

```bash
# 1. Server backend Rust (default: http://localhost:8000)
cargo run

# 2. Frontend Vite dev server (HMR Svelte & Tailwind)
npm run dev:vite

# 3. Queue worker (opsional, untuk background jobs)
cargo run -- queue:work
```

Akses aplikasi di browser:
- Halaman Welcome: `http://localhost:8000/`
- Halaman Login: `http://localhost:8000/login`
- Panel Admin (butuh login): `http://localhost:8000/admin`
- CRUD Category: `http://localhost:8000/admin/categories`

### Pengujian & Pemeriksaan Kualitas Kode

```bash
# Menjalankan seluruh test Rust
cargo test

# Linter Rust
cargo clippy --all-targets

# Typecheck Svelte & TypeScript
npm run types:check

# Lint & format check frontend
npm run check
```

---

## Cara Deploy (Production)

1. **Atur environment production**
   Pastikan variabel environment pada server produksi sudah diset dengan aman:
   ```ini
   APP_ENV=production
   APP_DEBUG=false
   APP_KEY=<generated-key>
   APP_URL=https://domain-anda.com
   DATABASE_URL=postgres://user:password@host:5432/nama_database
   INERTIA_SSR=false
   ```
   > Segera ubah password akun admin default (`admin@email.com`) setelah deploy ke produksi.

2. **Build aset frontend**
   ```bash
   npm ci
   npm run build
   ```
   *(Jika mengaktifkan `INERTIA_SSR=true`, gunakan `npm run build:ssr` untuk menghasilkan bundle client sekaligus `bootstrap/ssr/app.js`.)*

3. **Build binary Rust mode release**
   ```bash
   cargo build --release
   ```
   Binary hasil kompilasi berada di `target/release/larustdua`.

4. **Jalankan migration di server produksi**
   ```bash
   ./target/release/larustdua migrate --force
   ```

5. **Jalankan aplikasi**
   ```bash
   # Web server utama
   ./target/release/larustdua

   # Queue worker (jalankan sebagai proses/service terpisah)
   ./target/release/larustdua queue:work

   # Opsional: SSR server jika INERTIA_SSR=true
   node bootstrap/ssr/app.js
   ```

6. **Reverse Proxy & Process Manager**
   Untuk lingkungan produksi, jalankan binary di balik **systemd** (atau container Docker) serta gunakan reverse proxy seperti **Nginx** atau **Caddy** untuk HTTPS/TLS dan forwarding trafik ke port aplikasi.

---

## Lisensi

Proyek ini menggunakan lisensi [MIT](https://opensource.org/licenses/MIT).
