// tuita embeds: sizes every tuita embed iframe on this page to the height of its content.
// Include it once per page, after or before the iframes:
//   <script src="https://YOUR-INSTANCE/embed.js" async></script>
// An embed reports its height with postMessage; this script only listens to frames that come from
// the instance that served it, and changes nothing but their height.
(function () {
	'use strict';
	if (window.tuitaEmbedSizer) return;
	window.tuitaEmbedSizer = true;

	var script = document.currentScript;
	var origin;
	try {
		origin = new URL(script && script.src ? script.src : location.href).origin;
	} catch (e) {
		return;
	}

	function frames() {
		return Array.prototype.filter.call(document.getElementsByTagName('iframe'), function (frame) {
			try {
				var url = new URL(frame.src, location.href);
				return url.origin === origin && url.pathname.indexOf('/embed/') === 0;
			} catch (e) {
				return false;
			}
		});
	}

	window.addEventListener('message', function (event) {
		var data = event.data;
		if (event.origin !== origin || !data || data.type !== 'tuita:embed-size') return;
		var height = Number(data.height);
		if (!(height > 0 && height < 100000)) return;
		frames().forEach(function (frame) {
			if (frame.contentWindow === event.source) frame.style.height = Math.ceil(height) + 'px';
		});
	});

	// The ping carries nothing, so it goes to any origin: a lazy frame may still be `about:blank`,
	// and a frame only answers a ping that comes from its parent.
	function ping() {
		frames().forEach(function (frame) {
			if (frame.contentWindow) frame.contentWindow.postMessage({ type: 'tuita:embed-ping' }, '*');
		});
	}
	ping();
	if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', ping);
	window.addEventListener('load', ping);
})();
