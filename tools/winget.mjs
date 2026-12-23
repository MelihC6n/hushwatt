// Writes the winget manifests of a published release into dist/winget:
//   node tools/winget.mjs [v0.1.0]
import { mkdirSync, writeFileSync } from "node:fs";
const repo = "MelihC6n/hushwatt", id = "MelihC6n.HushWatt", site = "https://melihc6n.github.io/hushwatt/";
const tag = process.argv[2];
const api = `https://api.github.com/repos/${repo}/releases/${tag ? `tags/${tag}` : "latest"}`;
const res = await fetch(api, { headers: { "User-Agent": "hushwatt-winget" } });
if (!res.ok) throw new Error(`${api}: ${res.status}`);
const rel = await res.json(), version = rel.tag_name.replace(/^v/, "");
const file = rel.assets.find(a => a.name === "HushWatt-Setup.exe");
const sha = file.digest.replace("sha256:", "").toUpperCase();
const head = (type, body) => `# yaml-language-server: $schema=https://aka.ms/winget-manifest.${type}.1.28.0.schema.json

PackageIdentifier: ${id}
PackageVersion: ${version}
${body}
ManifestType: ${type}
ManifestVersion: 1.28.0
`;
// The setup file knows its job from its name, which winget may change, so --install is explicit.
const files = {
  [`${id}.yaml`]: head("version", "DefaultLocale: en-US"),
  [`${id}.installer.yaml`]: head("installer", `Platform:
- Windows.Desktop
MinimumOSVersion: 10.0.22000.0
InstallerType: exe
Scope: user
InstallModes:
- interactive
- silent
InstallerSwitches:
  Silent: --install --silent
  SilentWithProgress: --install --silent
  Interactive: --install
UpgradeBehavior: install
ProductCode: HushWatt
ReleaseDate: ${rel.published_at.slice(0, 10)}
Installers:
- Architecture: x64
  InstallerUrl: ${file.browser_download_url}
  InstallerSha256: ${sha}`),
  [`${id}.locale.en-US.yaml`]: head("defaultLocale", `PackageLocale: en-US
Publisher: HushWatt
PublisherUrl: https://github.com/MelihC6n
PublisherSupportUrl: https://github.com/${repo}/issues
PackageName: HushWatt
PackageUrl: ${site}
License: MIT
LicenseUrl: https://github.com/${repo}/blob/main/LICENSE
ShortDescription: Tray app that switches between Performance, Balanced and Quiet power modes on Windows 11
Description: |-
  HushWatt switches the Windows 11 power mode from the taskbar, with separate choices for plugged in and on battery.
  It shows when Windows runs a different mode than the one you picked, for example while energy saver is on.
  Quiet also limits the processor speed. The original value is restored when you leave Quiet or exit.
  No administrator rights, driver or background service.
Moniker: hushwatt
Tags:
- battery
- laptop
- power-management
- power-mode
- power-saving
- quiet
- system-tray
- windows-11
ReleaseNotesUrl: ${rel.html_url}`),
  [`${id}.locale.tr-TR.yaml`]: head("locale", `PackageLocale: tr-TR
PackageUrl: ${site}tr/
License: MIT
ShortDescription: Windows 11'de Performans, Dengeli ve Sessiz güç modları arasında geçiş yapan tepsi uygulaması
Description: |-
  HushWatt, Windows 11 güç modunu görev çubuğundan değiştirir; priz ve batarya için ayrı seçim tutar.
  Windows seçtiğinden başka bir mod uyguluyorsa, örneğin enerji tasarrufu açıkken, bunu gösterir.
  Sessiz mod işlemci hızını da sınırlar. Sessiz'den ayrılınca ya da çıkınca özgün değer geri yüklenir.
  Yönetici yetkisi, sürücü ya da arka plan hizmeti gerekmez.`),
};
const dir = new URL(`../dist/winget/manifests/m/MelihC6n/HushWatt/${version}/`, import.meta.url);
mkdirSync(dir, { recursive: true });
for (const [name, text] of Object.entries(files)) writeFileSync(new URL(name, dir), text);
console.log(`${Object.keys(files).length} files for ${id} ${version}`);
