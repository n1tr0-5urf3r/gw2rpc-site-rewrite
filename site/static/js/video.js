// The clip of the live map only loads and plays while it can be seen, and not at all for
// visitors who prefer less motion. They see the picture instead.
const clip = document.getElementById('map-clip')

if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
  new IntersectionObserver(([entry]) => {
    if (entry.isIntersecting) clip.play().catch(() => {})
    else clip.pause()
  }, { threshold: 0.25 }).observe(clip)
}

// Loads the YouTube player only after a click, so that YouTube gets no data before that.
const button = document.getElementById('video')

button.addEventListener('click', () => {
  const player = document.createElement('iframe')
  player.className = 'video'
  player.title = 'Guild Wars 2 - Rich Presence v2.5'
  player.allow = 'autoplay; encrypted-media; fullscreen; picture-in-picture'
  // The server sends "Referrer-Policy: same-origin". YouTube refuses to play without a referrer.
  player.referrerPolicy = 'strict-origin-when-cross-origin'
  player.src = `https://www.youtube-nocookie.com/embed/${button.dataset.video}?autoplay=1`
  button.replaceWith(player)
  player.focus()
})
