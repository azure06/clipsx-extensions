# Base64

Encodes captured text as plain Base64 and bounded binary representations as
MIME-preserving data URLs. PNG, JPEG, WebP, GIF, AVIF, BMP, and icon results
open as host-rendered, durable clip-owned result tabs after Decode; the package recognizes
those formats from bounded binary signatures when raw Base64 has no MIME
declaration. Other binary results show their media type and size. Decoding
restores UTF-8 text, explicit data-URL media types, or bounded generic binary
bytes without reading copied file paths.

ClipsX labels a clip as Base64 and offers Decode when it recognizes a valid
Base64 data URL, readable decoded UTF-8, or a supported image signature. The
recognizer accepts canonical standard and URL-safe Base64, with or without
padding, and line-wrapped input. Other text is offered Encode. To decode raw
binary with no recognizable signature, prefix the payload with
`data:application/octet-stream;base64,` before copying it into ClipsX.
Encoding is limited to 7 MiB so output stays below the host budget.

The setup selector supplies
`operation`; there is no duplicate operation field. Conversion runs locally and
returns a named `converted` output with Result and Compare views. No model,
network request, or automatic clipboard write is involved.

Build and validate the local archive with:

```powershell
npm run package -- base64 dist/base64-2.0.1-v3.2.clipsx
```
