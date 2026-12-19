# Rattle Eats Rust on First Pair

slug: rattle-eats-rust
shelf: programming
default_edition: full

## Ownership

This repository owns both manuscripts, examples, artwork and the interactive first chapter. First Pair hosts the catalog and readers. Keep the original artwork. Use the rendered jackets with the corrected chiefscientist.org line.

## Build

Run the example checks from README.md. Render the jackets before committing an artwork change. Build both books from the same clean pushed source.

```sh
typst compile --ppi 72 cover/jacket.typ cover/original.png
typst compile --ppi 72 --input edition=dudley cover/jacket.typ cover/dudley.png
node intro/build.mjs
../firstpair/publishing/scripts/build-library-book.sh --repo-root "$PWD"
../firstpair/publishing/scripts/build-library-book.sh --repo-root "$PWD" --config book.build.dudley.json
```

## Publish

Follow First Pair’s MANUAL.md. After full release approval run each command with --dry-run first. Verify live routes and iCloud copies before continuing.

```sh
repo=$PWD
cd ../firstpair
npm run library:publish -- "$repo" --full --version-label "First Edition" --tutorial "$repo/build/Rattle-eats-Rust.html" --no-deploy
npm run library:publish -- "$repo/dudley/dist" --full --slug rattle-eats-rust --shelf programming --version dudley --version-label "Dudley Edition" --no-deploy
```
