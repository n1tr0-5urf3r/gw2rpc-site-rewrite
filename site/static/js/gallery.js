// Opens the community screenshots in full size.

const wall = document.getElementById('wall')
const viewer = document.getElementById('viewer')
const shots = [...wall.querySelectorAll('.shot')]
const picture = viewer.querySelector('img')
const caption = viewer.querySelector('figcaption')
let current = 0

function show(index) {
  current = (index + shots.length) % shots.length
  const { src, alt } = shots[current].querySelector('img')
  picture.src = src
  picture.alt = alt
  caption.textContent = alt.replace('Discord status: ', '')
}

shots.forEach((shot, index) => shot.addEventListener('click', () => { show(index); viewer.showModal() }))

viewer.addEventListener('click', (event) => {
  const step = event.target.dataset.step
  if (step) show(current + Number(step))
  else if (event.target === viewer) viewer.close() // a click beside the picture
})

viewer.addEventListener('keydown', (event) => {
  if (event.key === 'ArrowLeft') show(current - 1)
  if (event.key === 'ArrowRight') show(current + 1)
})

viewer.addEventListener('close', () => shots[current].focus())

document.getElementById('wall-more').addEventListener('click', () => {
  wall.classList.add('is-open')
  shots[3].focus()
})
