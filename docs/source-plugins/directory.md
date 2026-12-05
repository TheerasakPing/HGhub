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
          "publisherKeyFingerprint": "optional-advisory-fingerprint"
        }
      ]
    }

## Validation and limits

- schemaVersion must equal 1; name is required.
- sources may contain at most 100 entries. Source IDs must be valid and unique.
- Directory URLs and package URLs must use HTTPS and contain no URL credentials.
- A package URL must use the exact same origin as the directory document. This keeps package delivery on the directory's declared host.
- The directory response is limited to 512 KiB. Redirects are restricted to the original directory origin.
- Optional display fields have bounded lengths. homepageUrl must also use HTTPS.
- The device stores only directory URLs. Directory contents are fetched again when Source Center opens.

## Trust model

Directory metadata is untrusted display data. publisherKeyFingerprint is informational only and is never used to establish trust.

The package is independently parsed and validated by the existing Source Package v1 importer. Ed25519 signatures are verified against keys built into the application. A self_signed status proves that the package bytes match the included signature; it does not prove the publisher's identity. unsigned means there is no signature. A broken or unverifiable signature is rejected.

The Allow untrusted Sources preference controls unsigned and self-signed package imports and updates. Turning it off rejects those packages unless their signature matches a built-in trusted key. This fork currently has no built-in publisher keys configured, so strict mode blocks third-party plugin packages. The app-generated MacCMS adapter remains available because its JavaScript is bundled in the client; the subscription endpoint is still user-selected.

Only publish source packages you own or are authorized to distribute. A source plugin is executable code inside the app's constrained QuickJS host and should be reviewed before installation. A directory listing, HTTPS connection, publisher name, repository stars, or self-declared fingerprint is not a security audit.

## Publishing recommendations

- Prefer a stable package URL under the same origin as the directory.
- Provide a license and project homepage, and keep source IDs stable.
- Sign releases with an Ed25519 key and publish the fingerprint out of band.
- Never label a source as officially trusted unless the application build includes and verifies its publisher key.
- Do not list endpoints that redistribute copyrighted works without authorization.
