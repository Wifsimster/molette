// Builds the installer of a version, and the manifest installed copies read to
// find it, into release/. Usage: node release.mjs 1.2.3
import { execSync } from "node:child_process"
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs"
import { join, resolve } from "node:path"

const INSTALLER = "Molette_x64.msi"
const DOWNLOADS = "https://github.com/Wifsimster/molette/releases/download"

const version = process.argv[2]
if (!/^\d+\.\d+\.\d+$/.test(version ?? "")) throw new Error(`not a version: ${version}`)

const app = resolve(import.meta.dirname, "..")
const root = resolve(app, "../..")
const tauri = join(app, "src-tauri")
const run = (command, cwd) => execSync(command, { cwd, stdio: "inherit" })

// The repository keeps 0.0.0: the version only exists in what is released.
const manifest = join(tauri, "Cargo.toml")
writeFileSync(
  manifest,
  readFileSync(manifest, "utf8").replace(/^version = ".*"$/m, `version = "${version}"`)
)

const programs = ["molette-agent", "molette-overlay"].map((name) => ({
  built: join(root, "target/release", `${name}.exe`),
  bundled: join(tauri, "binaries", `${name}-x86_64-pc-windows-msvc.exe`),
}))
// CI restores them when the engine's sources have not changed.
if (!process.env.CI || !programs.every(({ bundled }) => existsSync(bundled))) {
  run("cargo build --locked --release -p molette-agent -p molette-overlay", root)
  mkdirSync(join(tauri, "binaries"), { recursive: true })
  for (const { built, bundled } of programs) copyFileSync(built, bundled)
}
run("pnpm tauri build", app)

const bundles = join(tauri, "target/release/bundle/msi")
const built = readdirSync(bundles).find((name) => name.startsWith(`Molette_${version}_`) && name.endsWith(".msi"))
if (!built) throw new Error("no installer was built")
const release = join(root, "release")
mkdirSync(release, { recursive: true })
copyFileSync(join(bundles, built), join(release, INSTALLER))
writeFileSync(
  join(release, "latest.json"),
  JSON.stringify(
    {
      version,
      pub_date: new Date().toISOString(),
      platforms: {
        "windows-x86_64": {
          signature: readFileSync(join(bundles, `${built}.sig`), "utf8"),
          url: `${DOWNLOADS}/v${version}/${INSTALLER}`,
        },
      },
    },
    null,
    2
  )
)
