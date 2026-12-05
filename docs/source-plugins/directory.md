# HGhubX Source Directory schema v1

Source Center can load a user-selected, metadata-only directory over HTTPS. A directory is an index, not a package signer and not a content provider. HGhubX does not ship a default third-party source list.

## Example

Host a JSON document such as hghubx-sources.json:

    {
      "schemaVersion": 1,
      "name": "Example community directory",
      "description": "Only list sources you are permitted to redistribute.",
      "updatedAt": "2026-12-05T00:00:00Z",
      "sources": [
        {
          "id": "org.example.public-domain",
          "name": "Public-domain collection",
          "description": "A sample entry; replace it with a real package you control.",
          "author": "Example Publisher",
          "version": "1.0.0",
          "category": "Public domain",
          "language": "en",
          "license": "CC0",
          "packageUrl": "https://catalog.example.org/packages/public-domain.json",
          "homepageUrl": "https://catalog.example.org",
          "publisherKeyFingerprint": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        }
      ]
    }

## Validation and limits

- schemaVersion must equal 1; name is required.
- sources may contain at most 100 entries. Source IDs must be valid and unique.
- Directory URLs and package URLs must use HTTPS and contain no URL credentials.
- A package URL must use the exact same origin as the directory document. This keeps package delivery on the directory's declared host.
- The directory response is limited to 512 KiB. Redirects are restricted to the original directory origin.
- Optional display fields have bounded lengths. homepageUrl must also use HTTPS. publisherKeyFingerprint, when present, must be a full 64-hex-digit SHA-256 fingerprint (colons may separate byte pairs).
- The device stores directory URLs and a bounded local cache of metadata. Entries are revalidated when Source Center opens, every 15 minutes while visible (once the six-hour freshness window expires), and after network connectivity returns. A failed refresh retains the last known-good catalog for offline browsing; a manual refresh is always available.

## Trust model

Directory metadata is untrusted display data. publisherKeyFingerprint is an optional 64-hex-digit SHA-256 display hint (optionally colon-separated); it only indicates whether the entry claims a key the user has pinned. It is never used to establish trust or replace verification of the package signature.

The package is independently parsed and validated by the existing Source Package v1 importer. Ed25519 signatures are verified against keys built into the application or keys that the user has explicitly pinned in the local Trusted Publisher manager. The user must compare the displayed SHA-256 fingerprint with a publisher-controlled, independent channel before pinning a key. Directory metadata is never accepted as the source of truth for that comparison. A self_signed status proves that the package bytes match the included signature; it does not prove the publisher's identity. unsigned means there is no signature. A broken or unverifiable signature is rejected.

The Allow untrusted Sources preference controls future unsigned and self-signed package imports and updates. Turning it off rejects unsigned packages and rejects signed packages unless the signature verifies with a built-in or user-pinned key. It does not automatically disable packages that were already installed. User-pinned keys are stored in the app-local source registry and can be removed there; removing a key affects future imports and updates, not packages that were already installed. The registry limits the local trust list to 100 publishers. The app-generated MacCMS adapter remains available because its JavaScript is bundled in the client; the subscription endpoint is still user-selected.

Only publish source packages you own or are authorized to distribute. A source plugin is executable code inside the app's constrained QuickJS host and should be reviewed before installation. A directory listing, HTTPS connection, publisher name, repository stars, or self-declared fingerprint is not a security audit.

## Publishing recommendations

- Prefer a stable package URL under the same origin as the directory.
- Provide a license and project homepage, and keep source IDs stable.
- Sign releases with an Ed25519 key and publish the fingerprint out of band.
- Never label a source as officially trusted based only on a directory fingerprint. A publisher is trusted only after its key is pinned from an independently verified fingerprint and the package signature matches that key.
- Do not list endpoints that redistribute copyrighted works without authorization.
