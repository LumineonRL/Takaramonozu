import vue from '@vitejs/plugin-vue'
import { defineConfig, type Plugin } from 'vite'

const CSP = [
    "default-src 'self'",
    "script-src 'self' 'wasm-unsafe-eval'",
    "img-src 'self' https://lumineonrl.github.io",
    "object-src 'none'",
    "base-uri 'none'",
    "form-action 'none'",
].join('; ')

const csp: Plugin = {
    name: 'csp',
    apply: 'build',
    transformIndexHtml: () => [
        { tag: 'meta', attrs: { 'http-equiv': 'Content-Security-Policy', content: CSP }, injectTo: 'head-prepend' },
    ],
}

export default defineConfig({
    plugins: [vue(), csp],
    publicDir: '../archive',
})
