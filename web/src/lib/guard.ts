/** Where a person may be, given the session: the route guard's rules. */

export type GuardState = {
	loaded: boolean;
	isApp: boolean;
	/** The Android app knows which business server to talk to. */
	hasServer: boolean;
	needsSetup: boolean;
	user: { is_admin: boolean; employee_id: number | null } | null;
	/** Admin who switched to "My account". */
	isPersonal: boolean;
};

/** Pages that work without signing in and render without the app shell. */
export const isPublic = (path: string) => /^\/(login|setup|connect|i\/|r\/|dev\/)/.test(path);
export const isEmployeeArea = (path: string) => path === '/me' || path.startsWith('/me/');

/** Where the person should be instead of `path`, or null when the page is fine. */
export function redirectFor(s: GuardState, path: string): string | null {
	if (!s.loaded) return null;
	if (s.isApp && !s.hasServer) return path === '/connect' || path.startsWith('/i/') || path.startsWith('/r/') ? null : '/connect';
	if (s.needsSetup) return path.startsWith('/setup') ? null : '/setup';
	const user = s.user;
	if (!user) return isPublic(path) && !path.startsWith('/setup') ? null : '/login';
	if (path === '/login') return user.is_admin && !s.isPersonal ? '/' : '/me';
	if (isPublic(path)) return null;
	if (!user.is_admin && !isEmployeeArea(path)) return '/me';
	if (isEmployeeArea(path) && !user.employee_id) return '/';
	return null;
}
