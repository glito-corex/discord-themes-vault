const searchInput = document.getElementById('docSearch');
const sections = [...document.querySelectorAll('[data-search]')];
const navLinks = [...document.querySelectorAll('.nav-link')];
const menuToggle = document.getElementById('menuToggle');
const sidebar = document.getElementById('sidebar');

function filterDocumentation(query) {
  const value = query.trim().toLowerCase();
  let firstMatch = null;

  sections.forEach(section => {
    const haystack = (section.dataset.search + ' ' + section.innerText).toLowerCase();
    const matches = !value || haystack.includes(value);
    section.hidden = !matches;
    if (matches && !firstMatch) firstMatch = section;
  });

  navLinks.forEach(link => {
    const target = document.querySelector(link.getAttribute('href'));
    link.hidden = Boolean(value) && (!target || target.hidden);
  });

  let empty = document.getElementById('noResults');
  if (value && !firstMatch) {
    if (!empty) {
      empty = document.createElement('p');
      empty.id = 'noResults';
      empty.className = 'no-results';
      empty.textContent = 'No documentation sections matched your search.';
      document.querySelector('.content').prepend(empty);
    }
    empty.style.display = 'block';
  } else if (empty) {
    empty.style.display = 'none';
  }
}

searchInput.addEventListener('input', event => filterDocumentation(event.target.value));

document.addEventListener('keydown', event => {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault();
    searchInput.focus();
  }
  if (event.key === 'Escape') {
    searchInput.value = '';
    filterDocumentation('');
    searchInput.blur();
  }
});

navLinks.forEach(link => {
  link.addEventListener('click', () => {
    navLinks.forEach(item => item.classList.remove('active'));
    link.classList.add('active');
    sidebar.classList.remove('open');
    menuToggle.setAttribute('aria-expanded', 'false');
  });
});

menuToggle.addEventListener('click', () => {
  const isOpen = sidebar.classList.toggle('open');
  menuToggle.setAttribute('aria-expanded', String(isOpen));
});

const observer = new IntersectionObserver(entries => {
  entries.forEach(entry => {
    if (!entry.isIntersecting) return;
    const active = navLinks.find(link => link.getAttribute('href') === '#' + entry.target.id);
    if (active) {
      navLinks.forEach(link => link.classList.toggle('active', link === active));
    }
  });
}, { rootMargin: '-18% 0px -70% 0px' });

sections.forEach(section => observer.observe(section));
