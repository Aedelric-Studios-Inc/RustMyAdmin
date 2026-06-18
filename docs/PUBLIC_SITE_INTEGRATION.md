# Public site integration

RustMyAdmin publishes `/content/site.json`. Your public site can stay static and pull that file.

Minimal frontend example:

```html
<script type="module">
const content = await fetch('/content/site.json', { cache: 'no-store' }).then(r => r.json());
document.title = content.site_title;
document.querySelector('[data-site-title]').textContent = content.site_title;
document.querySelector('[data-tagline]').textContent = content.tagline;
const home = content.pages.find(p => p.slug === 'index' && p.status === 'published');
if (home) {
  document.querySelector('[data-hero-title]').textContent = home.hero_title;
  document.querySelector('[data-hero-subtitle]').textContent = home.hero_subtitle;
}
</script>
```

For maximum performance later, add a tiny Rust static renderer that reads `site.json` and writes real `index.html`, `games/index.html`, etc. That gives you WordPress-like editing with static-site speed.
