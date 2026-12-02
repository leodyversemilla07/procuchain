type Route = { url: () => string };

const route = (url: string): Route => ({ url: () => url });

export const about = route('/about');
export const contact = route('/contact');
export const dashboard = route('/dashboard');
export const home = route('/');
export const login = route('/login');
export const logout = route('/logout');
export const team = route('/team');
export const workflow = route('/workflow');
