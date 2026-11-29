// Embeds: the embed pages inside another site's `<iframe>`, and the dialog that hands out their code.
//
// In an embed page (`[data-island="embed"]`, rendered by `embed::embed_frame`), while it is framed:
//   - posts `{type: 'tuita:embed-size', height}` to the parent window when the page loads, whenever
//     the card's height changes, and when the parent asks with `{type: 'tuita:embed-ping'}`. The
//     host page's `/embed.js` (assets/static/embed.js) sets the iframe's height from it.
//   - opens every followed link in a new tab, so a click never navigates the frame.
//
// In the app, the embed-code dialog (`dialog#embed-code`, `embed::embed_dialog`):
//   - `button[data-act="embed"]` with `data-embed-path` (`/embed/@ada` or `/embed/@ada/<post>`),
//     `data-embed-title` (the iframe's accessible name) and, for a profile, `data-embed-profile`
//     opens it, the layout choice `[data-embed-layouts]` shown for a profile only;
//   - the `embed-layout` and `embed-theme` radios rebuild the preview `iframe[data-embed-preview]`
//     (sized from its own reports) and the code in `textarea[data-embed-code]`;
//   - `[data-act="embed-copy"]` copies the code and toasts `embed_copied`, or selects it and toasts
//     `embed_copy_failed`.

/** The message an embed sends with its height. */
export const SIZE = 'tuita:embed-size';
/** The message a host sends to ask every embed for its height again. */
export const PING = 'tuita:embed-ping';

/** The iframe height an embed code starts with, by kind, before the embed reports its own. */
export const HEIGHTS = { post: 360, card: 220, posts: 720, full: 480 };

/** The size message for a card `height` CSS pixels tall. */
export function sizeMessage(height) {
	return { type: SIZE, height: Math.max(0, Math.ceil(height)) };
}

/** The URL of an embed: `path` on `origin`, a profile `layout` (`''`, `posts`, `full`) and a `theme` (`''`, `light`, `dark`). */
export function embedUrl(origin, path, layout = '', theme = '') {
	const url = new URL(layout ? `${path}/${layout}` : path, origin);
	if (theme) url.searchParams.set('theme', theme);
	return url.href;
}

const attr = (value) =>
	String(value).replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/**
 * The code a site pastes: the iframe and the script that sizes it, from `origin`. The iframe is
 * rounded like the card inside it, which clips the opaque backdrop a browser paints behind a frame
 * whose colour scheme differs from the host page's.
 */
export function snippet({ src, title, height, origin }) {
	return (
		`<iframe src="${attr(src)}" title="${attr(title)}" class="tuita-embed" ` +
		`style="width:100%;max-width:550px;border:0;border-radius:18px" height="${Math.ceil(height)}" loading="lazy" allowfullscreen></iframe>\n` +
		`<script src="${attr(origin)}/embed.js" async></script>`
	);
}

const toast = (detail) => document.dispatchEvent(new CustomEvent('tuita-toast', { detail }));
const clientString = (key) => {
	try {
		return JSON.parse(document.getElementById('tuita-l10n')?.textContent ?? '{}')[key] ?? key;
	} catch {
		return key;
	}
};

/** Wires an embed page that another page frames. */
function frame(root) {
	const report = () => parent.postMessage(sizeMessage(root.getBoundingClientRect().bottom + scrollY), '*');
	new ResizeObserver(report).observe(root);
	addEventListener('message', (event) => {
		if (event.source === parent && event.data?.type === PING) report();
	});
	addEventListener('load', report);
	report();

	document.addEventListener(
		'click',
		(event) => {
			const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
			if (!link) return;
			link.target = '_blank';
			link.rel = 'noopener';
		},
		true
	);
}

/** What the dialog shows: the embed page path, the iframe title, whether it is a profile. */
let shown = null;

function refresh(dialog) {
	if (!shown) return;
	const layout = shown.profile ? (dialog.querySelector('[name="embed-layout"]:checked')?.value ?? '') : '';
	const theme = dialog.querySelector('[name="embed-theme"]:checked')?.value ?? '';
	const kind = shown.profile ? layout || 'card' : 'post';
	const src = embedUrl(location.origin, shown.path, layout, theme);
	const preview = dialog.querySelector('iframe[data-embed-preview]');
	if (preview && preview.getAttribute('src') !== src) {
		preview.style.height = `${HEIGHTS[kind]}px`;
		preview.src = src;
	}
	const code = dialog.querySelector('textarea[data-embed-code]');
	if (code) code.value = snippet({ src, title: shown.title, height: HEIGHTS[kind], origin: location.origin });
}

function open(button) {
	const dialog = document.getElementById('embed-code');
	if (!(dialog instanceof HTMLDialogElement) || !button.dataset.embedPath) return;
	shown = {
		path: button.dataset.embedPath,
		title: button.dataset.embedTitle ?? '',
		profile: 'embedProfile' in button.dataset
	};
	const layouts = dialog.querySelector('[data-embed-layouts]');
	if (layouts) layouts.hidden = !shown.profile;
	for (const name of ['embed-layout', 'embed-theme']) {
		const first = dialog.querySelector(`[name="${name}"]`);
		if (first) first.checked = true;
	}
	refresh(dialog);
	if (!dialog.open) dialog.showModal();
}

async function copy(dialog) {
	const code = dialog.querySelector('textarea[data-embed-code]');
	if (!code) return;
	try {
		await navigator.clipboard.writeText(code.value);
		toast(clientString('embed_copied'));
	} catch {
		code.focus();
		code.select();
		toast(clientString('embed_copy_failed'));
	}
}

if (typeof document !== 'undefined' && !document.documentElement.dataset.embedBound) {
	document.documentElement.dataset.embedBound = '';

	const root = document.querySelector('[data-island="embed"]');
	if (root && window.parent !== window) frame(root);

	document.addEventListener('click', (event) => {
		const button = event.target instanceof Element ? event.target.closest('button[data-act]') : null;
		if (!button) return;
		if (button.dataset.act === 'embed') open(button);
		if (button.dataset.act === 'embed-copy') {
			const dialog = button.closest('dialog');
			if (dialog) void copy(dialog);
		}
	});

	document.addEventListener('change', (event) => {
		const input = event.target instanceof Element ? event.target.closest('[name="embed-layout"], [name="embed-theme"]') : null;
		const dialog = input?.closest('dialog#embed-code');
		if (dialog) refresh(dialog);
	});

	// The preview is an embed too: size it from its reports.
	addEventListener('message', (event) => {
		if (event.origin !== location.origin || event.data?.type !== SIZE) return;
		const preview = document.querySelector('#embed-code iframe[data-embed-preview]');
		const height = Number(event.data.height);
		if (preview && preview.contentWindow === event.source && height > 0) preview.style.height = `${height}px`;
	});
}
