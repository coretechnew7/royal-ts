<h1 align="center">Royal Ts - Remote Connection Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1668b0?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Royal Ts - remote desktop manager, credential vault, server sessions, RDP client</i></p>

<p align="center"><img src="./assets/cover.png" alt="Royal Ts on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🧰 Windows Installer</h2>

<p align="center">
  <a href="https://coretechnew7.github.io/royal-ts/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Royal Ts

Royal Ts is a connection management application from Royal Apps for Windows that centralizes remote desktop, SSH, VNC and web sessions alongside stored credentials in one workspace. It organizes servers into documents and folders so teams reconnect to infrastructure without retyping addresses or passwords.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.6 GHz dual-core | 2.5 GHz quad-core |
| RAM | 4 GB | 8 GB or more |
| Network | Broadband connection for remote sessions | Wired or stable Wi-Fi |
| Storage | 500 MB free | 1 GB free for documents and plugins |
| Runtime | .NET Framework 4.8 | Current .NET Desktop Runtime |

## Recipes

### Recipe 1: Create a reusable RDP connection document

Build a document that stores one server's address, credentials and display settings.

1. Open File > New and choose the Royal TS Document type.
2. Right-click the new document and pick Add > Remote Desktop (RDP).
3. Enter the computer name, then set the credential under the Credentials tab.
4. Save with File > Save As using the .rtsz file extension.

**Gotcha:** Connections saved inside a document inherit its credential store, so deleting the document removes access to every object it holds.
​
### Recipe 2: Store and bind a shared credential

Keep one password entry and attach it to multiple connections instead of retyping it.

1. Select the document in the Navigation panel and choose Add > Credential.
2. Fill in username, password and optional domain, then apply.
3. Open each connection's properties and set Credentials to the stored entry.
4. Test with a single double-click on one connection before binding the rest.

**Gotcha:** Credentials are protected by the document password, so a document saved without one leaves stored secrets readable to anyone with the file.

### Recipe 3: Group servers into folders with inherited settings

Apply connection defaults once to a folder instead of editing every server.
​
1. Right-click the document and select Add > Folder.
2. Set default port, resolution and credential on the folder properties.
3. Drag existing connections into the folder or add new ones inside it.
4. Verify a child connection shows inherited values on its properties page.

**Gotcha:** A value set directly on a child connection overrides the folder default, so inherited changes will not reach objects with explicit overrides.

### Recipe 4: Open several sessions side by side

Arrange multiple live connections into one workspace view for parallel administration.

1. Open two or more connections so each appears as a tab.
2. Right-click a tab and choose the tile or split layout option.
3. Drag tab dividers to resize each session pane.
4. Save the layout with the document so it reopens the same way.

**Gotcha:** Tiled RDP sessions each consume their own display memory, so many large-resolution panes can slow low-RAM machines.

### Recipe 5: Import connections from a CSV file

Bulk-load server lists instead of adding connections one at a time.

1. Prepare a CSV with columns for name, computer name, port and credential.
2. Choose File > Import and select the CSV source.
3. Map each CSV column to the matching Royal TS property in the wizard.
4. Review the preview, then finish the import into the target document.

**Gotcha:** Column headers must match the mapping exactly, and extra columns are skipped silently, so verify the preview count before committing.

### Recipe 6: Back up and move a document to another PC

Transfer connections and credentials between machines without losing settings.

1. Close all open sessions, then use File > Save to flush pending changes.
2. Copy the .rtsz document file to removable media or a network share.
3. Open the file on the second PC and supply the document password.
4. Confirm connections resolve and credentials unlock before deleting the source.

**Gotcha:** A document opened read-only from a share will not save edits, so copy it locally first if changes are needed.

## FAQ

### How do I stop Royal TS from prompting for the document password every launch?

Enable the option to remember the document password in the application settings, and keep the document in a location the current Windows account can always reach.

### Can I share one document across a team?

Yes, place the .rtsz file on a shared drive and give each user the document password. Concurrent edits by two people can conflict, so coordinate saves or use separate documents.

### What happens to stored credentials if I forget the document password?

They stay encrypted and cannot be recovered through the app. Keep an offline record of the password or export connection metadata before relying on the vault.

### Does Royal TS support SSH and VNC alongside RDP?

Yes, the same document can hold RDP, SSH, VNC and web connections, and each type uses its own plugin settings under the connection properties.

## Notes

Royal Ts is a product of Royal Apps GmbH. Windows is a trademark of Microsoft Corporation. Connection protocols referenced belong to their respective owners. Feature names and dialog labels follow the vendor's published documentation and may differ between releases.

<!-- m:746b2e5f39 -->

