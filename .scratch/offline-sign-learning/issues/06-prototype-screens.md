# Prototype the lesson and sentence screens in Rune

Type: prototype
Status: resolved
Blocked by: 04, 05

## Question

Build a throwaway Rune prototype to react to: one sign card with its frames + arrows looping, one
recall item, and one sentence-order exercise, in the chosen line-art style. Render each scene
headlessly to PNG with `cargo run -- --snap` and link the images from this ticket.

## Answer

The throwaway prototype was replaced by the real carousel and quiz screens; its render survives at
`snapshots/sign-example.png`. The shipped scenes are covered by the app's own snapshots
(`snapshots/app-*.png`).

