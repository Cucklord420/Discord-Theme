# ClearVision v7 overrides (Vencord)

This repo hosts **only** my personal overrides (variables + extra CSS) and imports the upstream ClearVision v7 CSS.

## Use with Vencord (online theme)
1. Open Vencord settings → **Themes**
2. Add this file’s **RAW** GitHub URL as an online theme:
   - `https://raw.githubusercontent.com/Cucklord420/Discord-Theme/main/theme.css`

## Use with Vencord (local theme)
1. Download `theme.css`
2. Put it here:
   - `%appdata%\vencord\themes`
3. Enable it in Vencord → Themes

## Notes
- If Discord updates classnames, the watermark-hiding selector may stop working.
- The four background images remain hotlinked from Imgur. Their availability and redistribution rights are recorded below; no image files are bundled.

## Network requirements and fallback

- The ClearVision CSS imports are pinned to one upstream commit, so upstream changes do not silently change the selected CSS revision. The online theme file and both pinned imports still require GitHub Raw access. The four background images remain live Imgur dependencies and can be unavailable or change independently; they are not cached locally because redistribution rights have not been verified.
- There is no automatic offline cache or fallback theme. If GitHub Raw is unavailable, the online theme or its ClearVision imports may fail to load. If Imgur is unavailable, the related backgrounds may be missing. To return to a known baseline while network access is unavailable, turn off this custom theme in Vencord and use Discord's normal appearance; re-enable it after access returns.
- For client acceptance, track [#13](https://github.com/Cucklord420/Discord-Theme/issues/13) and the image dependencies in [#26](https://github.com/Cucklord420/Discord-Theme/issues/26).

## Checking a theme update

The offline Rust tests in [tests/theme.rs](tests/theme.rs) check the import order, four image references, and the selectors for [ClearVision 7.0.1 credits](https://github.com/ClearVision/ClearVision-v7/blob/d36064149577a541b5e66de0b471c5c29128996b/src/theme/misc/_watermarks.scss) and [the app backdrop](https://github.com/ClearVision/ClearVision-v7/blob/d36064149577a541b5e66de0b471c5c29128996b/src/backend/_classes.scss#L273). Recheck those selectors when updating the pin.

For both the online URL and local file, record the date, Discord and Vencord versions, CSS revision and window size. Repeat in light and dark mode at narrow and wide widths.

| View | Check |
| --- | --- |
| Launch | Confirm both imports apply. With images unavailable, check text contrast and legibility on the home icon, wallpaper, profile popout and profile dialog. |
| Title and settings | Check the credit leaves no gap. Use title controls, open an ordinary ClearVision link and scroll both settings panes. |
| Modal and picker | Check dimming behind a modal and click a dialog control. Emoji and GIF pickers and a search header alone should leave the app undimmed. |
| Offline | Distinguish missing imports from missing images. Confirm disabling the theme restores usable controls. |

On 12-14-2026 the two pinned imports still matched the hashes below. GitHub Raw served plain text with `nosniff`. [Vencord desktop source](https://github.com/Vendicated/Vencord/blob/a27255465f7c22389c6347a666dce4d70153e520/src/main/csp/index.ts#L151-L157) assigns the CSS media type to stylesheets. A local Chrome 158 fixture replayed the pinned bytes with that type and checked the controls, scrolling and overlays. Unavailable imports and plain-text responses with `nosniff` left the base styles unapplied. Four image header checks returned HTTP 200 and `image/jpeg`. No images were fetched or bundled. Live Vencord behavior, contrast and image rights remain unverified.

## External dependency record (checked 11-22-2026; rechecked 11-30-2026)

- Rechecked on 11-30-2026: pinned and live `main.css` both returned HTTP 200 with SHA-256 `4dcc81f02543bfb9d65466d1b8ecd7165ded7c9cd4d5802f058a35b9030ada0f`; pinned and live `vencord.css` both returned HTTP 200 with SHA-256 `128da4bc86a2cf8e6ffc4af61700ae4a0008e87f87e1e3d124787ad125e39437`. All four Imgur `HEAD` requests returned HTTP 200 `image/jpeg`. This confirms availability and byte identity on that date only; it does not establish image redistribution rights. No image was downloaded or bundled.

- ClearVision's `main.css` and `vencord.css` imports are pinned to deployment commit [`f4dababa725309de554ad1aa46291003406a3d1e`](https://github.com/ClearVision/ClearVision-v7/commit/f4dababa725309de554ad1aa46291003406a3d1e) on the upstream `gh-pages` branch. Its deployment message identifies source commit [`d36064149577a541b5e66de0b471c5c29128996b`](https://github.com/ClearVision/ClearVision-v7/commit/d36064149577a541b5e66de0b471c5c29128996b). On the check date, both pinned files matched the currently served ClearVision URLs byte-for-byte: `main.css` SHA-256 `4dcc81f02543bfb9d65466d1b8ecd7165ded7c9cd4d5802f058a35b9030ada0f`; `vencord.css` SHA-256 `128da4bc86a2cf8e6ffc4af61700ae4a0008e87f87e1e3d124787ad125e39437`. ClearVision's source license is [Apache-2.0](https://github.com/ClearVision/ClearVision-v7/blob/d36064149577a541b5e66de0b471c5c29128996b/LICENSE). The CSS remains an external import, not a local cache, so loading it still requires network access to GitHub Raw; there is no guaranteed offline ClearVision fallback.
- The four Imgur references were checked with HTTP `HEAD`; each returned `200 image/jpeg`: [app wallpaper](https://i.imgur.com/XSOBwhH.jpg), [user popout](https://i.imgur.com/Vba2eQh.jpg), [user modal](https://i.imgur.com/gGlA6Od.jpg), and [home icon](https://i.imgur.com/mg6Y8LT.jpg). No image was downloaded or bundled, and redistribution rights were not verified. The images remain live dependencies; if Imgur is unavailable, the corresponding image may be missing. No offline replacement is provided.
- The ClearVision CSS bytes are unchanged from the live version observed on the check date; only their URLs are pinned. Actual Vencord loading, visual contrast, overlays, settings scrolling, and offline appearance still need a client smoke test; parser validation does not establish those behaviors.

## License

New original contributions use [AGPL v3](LICENSE), subject to [LICENSE-SCOPE.md](LICENSE-SCOPE.md). The pre-existing `theme.css` remains under the Unlicense; imported ClearVision styles keep Apache-2.0. Previously granted permissions are preserved.
