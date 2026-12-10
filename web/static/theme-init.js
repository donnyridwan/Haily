// Runs before the app paints so a dark-theme user never sees a white flash.
// Kept as a file (not inline) so the Content Security Policy can stay strict.
(function () {
	var pref = 'system';
	try {
		pref = localStorage.getItem('haily.theme') || 'system';
	} catch (e) {}
	var dark =
		pref === 'dark' ||
		(pref !== 'light' && window.matchMedia('(prefers-color-scheme: dark)').matches);
	document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light');
	try {
		var lang = localStorage.getItem('haily.locale');
		if (lang === 'id' || lang === 'en') document.documentElement.lang = lang;
	} catch (e) {}
})();
