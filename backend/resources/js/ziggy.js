const fallbackZiggy = {
  url: '',
  port: null,
  defaults: {},
  routes: {},
}

// Blade's @routes declares a global const, not a property on window.
const runtimeZiggy = typeof Ziggy !== 'undefined' ? Ziggy : fallbackZiggy

export { runtimeZiggy as Ziggy }
