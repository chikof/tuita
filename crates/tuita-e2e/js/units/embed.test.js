// Known-answer vectors for assets/js/embed.js.
const eq = (actual, expected, what) => {
	if (JSON.stringify(actual) !== JSON.stringify(expected)) {
		throw new Error(`${what}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
	}
};

export async function run(mod) {
	const origin = 'https://social.example';

	eq(mod.embedUrl(origin, '/embed/@ada/0190'), 'https://social.example/embed/@ada/0190', 'a post');
	eq(mod.embedUrl(origin, '/embed/@ada', ''), 'https://social.example/embed/@ada', 'the card');
	eq(mod.embedUrl(origin, '/embed/@ada', 'posts'), 'https://social.example/embed/@ada/posts', 'with posts');
	eq(
		mod.embedUrl(origin, '/embed/@ada', 'full', 'dark'),
		'https://social.example/embed/@ada/full?theme=dark',
		'full profile, dark'
	);
	eq(mod.embedUrl(origin, '/embed/@ada', '', ''), 'https://social.example/embed/@ada', 'no theme, no query');

	eq(mod.sizeMessage(311.2), { type: 'tuita:embed-size', height: 312 }, 'height rounded up');
	eq(mod.sizeMessage(-4), { type: 'tuita:embed-size', height: 0 }, 'never negative');

	eq(
		mod.snippet({
			src: 'https://social.example/embed/@ada?theme=light&x=1',
			title: 'Ada "the first" <coder>',
			height: 220,
			origin
		}),
		'<iframe src="https://social.example/embed/@ada?theme=light&amp;x=1" title="Ada &quot;the first&quot; &lt;coder&gt;" ' +
			'class="tuita-embed" style="width:100%;max-width:550px;border:0;border-radius:18px" height="220" loading="lazy" allowfullscreen></iframe>\n' +
			'<script src="https://social.example/embed.js" async></script>',
		'the code escapes its attributes and loads the sizer from the instance'
	);

	eq(Object.keys(mod.HEIGHTS).sort(), ['card', 'full', 'post', 'posts'], 'a start height per kind');
}
