import {readFileSync,writeFileSync,mkdirSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
process.chdir(fileURLToPath(new URL('.',import.meta.url)))
const read=name=>readFileSync(name,'utf8')
const base='https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/'
const art=readFileSync('../cover/rattle-eats-rust-headboard.png').toString('base64')
const html=`<!doctype html><html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Rattle Eats Rust · Interactive introduction</title>
<style>${read('style.css')}</style></head><body>
<nav class="top"><a class="firstpair-library-link" href="/">← First Pair</a><a href="/books/rattle-eats-rust/">Both editions</a><a href="/rattle-eats-rust/pdf/">PDF ↓</a></nav>
<header><figure><img src="data:image/png;base64,${art}" alt="Rattle Eats Rust"></figure>
<h1>Rattle <em>eats</em> Rust</h1>
<p>Alexy Khrabrov · <a href="#build">Try the dialect selector</a> · <a href="/read/rattle-eats-rust/">Read the book</a></p></header>
<main>${read('essay.html').replaceAll('@SRC@',base)}</main>
<script>${read('picker.js')}</script></body></html>`
mkdirSync('../build',{recursive:true})
writeFileSync('../build/Rattle-eats-Rust.html',html)
