// Lokal footer: shared by every Lokal app site. Master copy: ~/code/workbench/lokal-footer (don't edit a site's copy).
// - Deals a fresh random hand of Lokal app icons from lokal.theill.com/apps.json on every page load (never this site's
//   own app); the build has already written a hand into the page, so it looks complete without this script.
// - While the hand is spread (hover, keyboard focus, or the first tap on a touch screen), crossfades one card into an
//   app that isn't showing once a second. Off for people who turn off animations.
// - Signs up with fetch and Accept: application/json, so the visitor stays on the page (Lokal's worker allows
//   *.theill.com to read the answer). Without this script the form posts normally and lands on Lokal's newsletter page.
// - The paper plane (Peter, 2026-11-16): while the sign-up travels the button folds into a circle and the plane rocks;
//   when it lands the plane flies out to the right, turns back towards the icons and bursts into confetti halfway, in
//   the colours of the icons in the hand (Lokal serves them with CORS, so the canvas may read them).
(function () {
  var LOKAL = 'https://lokal.theill.com';
  var form = document.querySelector('.footer-lokal');
  if (!form) return;
  var hand = form.querySelector('.footer-lokal-apps');
  var cards = Array.prototype.slice.call(hand.querySelectorAll('.footer-lokal-card'));
  var apps = [];

  // Spreading: hover and focus are CSS; a tap on a touch screen opens the hand first, the second tap follows the link.
  function close() { hand.classList.remove('is-open'); }
  hand.addEventListener('click', function (e) {
    if (!hand.classList.contains('is-open') && matchMedia('(hover: none)').matches) { e.preventDefault(); hand.classList.add('is-open'); }
  });
  document.addEventListener('click', function (e) { if (!hand.contains(e.target)) close(); });
  form.addEventListener('mouseleave', close);
  addEventListener('blur', close);
  function spread() { return form.matches(':hover') || !!form.querySelector(':focus-visible') || hand.classList.contains('is-open'); }

  function others() { return apps.filter(function (a) { return !a.soon && !a.only && a.slug !== hand.dataset.self; }); }
  function top(card) { return card.lastElementChild; }
  function show(img, a) { img.crossOrigin = 'anonymous'; img.src = a.icon; img.title = a.name; img.dataset.slug = a.slug; }
  function deal(list) {
    apps = list;
    var pool = others();
    for (var i = pool.length - 1; i > 0; i--) { var j = Math.floor(Math.random() * (i + 1)), t = pool[i]; pool[i] = pool[j]; pool[j] = t; }
    cards.forEach(function (card, i) { if (pool[i]) show(top(card), pool[i]); });
  }
  fetch(LOKAL + '/apps.json').then(function (r) { return r.json(); }).then(function (d) { deal(d.apps || []); }).catch(function () {});

  if (!matchMedia('(prefers-reduced-motion: reduce)').matches) setInterval(function () {
    if (!apps.length || document.hidden || !spread()) return;
    var showing = cards.map(function (card) { return top(card).dataset.slug; });
    var fresh = others().filter(function (a) { return showing.indexOf(a.slug) < 0; });
    var idle = cards.filter(function (card) { return card.children.length === 1; });
    if (!fresh.length || !idle.length) return;
    var a = fresh[Math.floor(Math.random() * fresh.length)], card = idle[Math.floor(Math.random() * idle.length)];
    var old = top(card), next = new Image();
    next.alt = ''; next.width = next.height = 26; next.style.opacity = '0';
    next.onload = function () {
      card.appendChild(next);
      next.getBoundingClientRect();  // start the fade from 0
      next.style.opacity = '1'; old.style.opacity = '0';  // both at once, so icons with transparent corners don't show the old one
      setTimeout(function () { old.remove(); next.style.opacity = ''; }, 750);
    };
    show(next, a);
  }, 1000);

  // Sign-up without leaving the page, with the paper plane.
  var reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  var button = form.querySelector('button[type=submit]'), error = form.querySelector('.footer-news-error');
  var plane = button.querySelector('.plane');
  function centre(el) { var r = el.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }
  function fold() {
    var h = button.offsetHeight;
    button.style.width = button.offsetWidth + 'px'; button.style.height = h + 'px';
    button.getBoundingClientRect();
    button.style.width = h + 'px';
  }
  function unfold() { button.style.width = ''; button.style.height = ''; button.disabled = false; form.classList.remove('is-busy', 'is-flying'); }
  function fail(message) { unfold(); error.textContent = message; form.classList.add('is-error'); }
  function landed() { form.classList.remove('is-busy', 'is-flying'); button.disabled = false; form.classList.add('is-sent'); }

  // The most saturated colour of each icon in the hand, for the confetti.
  var FALLBACK = ['#E8662B', '#F2B33D', '#4F7CFF', '#2BB673', '#E04F8E', '#7A5CFF'];
  function palette() {
    var out = [];
    hand.querySelectorAll('.footer-lokal-card img').forEach(function (img) {
      try {
        var c = document.createElement('canvas'); c.width = c.height = 12;
        var x = c.getContext('2d'); x.drawImage(img, 0, 0, 12, 12);
        var d = x.getImageData(0, 0, 12, 12).data, best = null, score = -1;
        for (var i = 0; i < d.length; i += 4) {
          var mx = Math.max(d[i], d[i + 1], d[i + 2]), sat = mx - Math.min(d[i], d[i + 1], d[i + 2]);
          if (d[i + 3] < 200 || mx < 60) continue;
          if (sat > score) { score = sat; best = 'rgb(' + d[i] + ',' + d[i + 1] + ',' + d[i + 2] + ')'; }
        }
        if (best && score > 40) out.push(best);
      } catch (e) {}
    });
    return out.length >= 3 ? out : FALLBACK;
  }

  // A small burst from (x, y) in all directions, falling under gravity.
  function confetti(x, y, colours) {
    var layer = document.createElement('div'); layer.className = 'lokal-confetti'; layer.setAttribute('aria-hidden', 'true');
    document.body.appendChild(layer);
    var left = 26;
    for (var k = 0; k < 26; k++) {
      var p = document.createElement('i'), w = 4 + Math.random() * 3;
      p.style.width = w + 'px'; p.style.height = (Math.random() < .5 ? w : w * 1.8) + 'px';
      p.style.background = colours[k % colours.length];
      if (Math.random() < .35) p.style.borderRadius = '50%';
      layer.appendChild(p);
      var ang = Math.random() * 2 * Math.PI, speed = 170 * (.55 + Math.random() * .6);
      var vx = Math.cos(ang) * speed, vy = Math.sin(ang) * speed, dur = 900 + Math.random() * 500, spin = (Math.random() - .5) * 720, frames = [];
      for (var s2 = 0; s2 <= 10; s2++) {
        var t = s2 / 10 * dur / 1000;
        frames.push({ transform: 'translate(' + (x + vx * t) + 'px,' + (y + vy * t + 190 * t * t) + 'px) rotate(' + spin * s2 / 10 + 'deg)',
                      opacity: s2 < 7 ? 1 : 1 - (s2 - 7) / 3 });
      }
      p.animate(frames, { duration: dur, easing: 'linear', fill: 'forwards' }).onfinish = function () { if (--left === 0) layer.remove(); };
    }
  }

  // Out to the right, a U-turn up and back, straight for the icons, burst halfway. The icon points up-right (-45°),
  // so to face its direction of travel θ (degrees, screen axes) it turns θ + 45°.
  function fly() {
    form.classList.remove('is-busy'); form.classList.add('is-flying');
    if (reduce || !plane.animate) { landed(); return; }
    var colours = palette(), start = centre(plane), target = centre(hand), deg = function (r) { return r * 180 / Math.PI; };
    var R = 22, out = Math.max(10, Math.min(58, innerWidth - start[0] - R - 24));   // stay on screen on a phone
    var pts = [];
    for (var i = 0; i <= 6; i++) { var u = i / 6; pts.push([out * u, -18 * u * u, -deg(Math.atan2(36 * u, out))]); }
    var cx = out, cy = -18 - R;
    for (var k = 1; k <= 12; k++) {
      var phi = Math.PI / 2 - Math.PI * k / 12;
      pts.push([cx + R * Math.cos(phi), cy + R * Math.sin(phi), deg(Math.atan2(-Math.cos(phi), Math.sin(phi)))]);
    }
    var top = pts[pts.length - 1], tx = target[0] - start[0], ty = target[1] - start[1];
    var mx = (top[0] + tx) / 2, my = (top[1] + ty) / 2, head = deg(Math.atan2(my - top[1], mx - top[0]));
    top[2] = head;
    for (var j = 1; j <= 8; j++) { var w2 = j / 8; pts.push([top[0] + (mx - top[0]) * w2, top[1] + (my - top[1]) * w2, head]); }
    var frames = pts.map(function (p, n) {
      return { transform: 'translate(' + p[0] + 'px,' + p[1] + 'px) rotate(' + (p[2] + 45) + 'deg)', offset: n <= 18 ? n / 18 * .55 : .55 + (n - 18) / 8 * .45 };
    });
    var flight = plane.animate(frames, { duration: 900 + Math.min(900, Math.hypot(mx - top[0], my - top[1]) * 1.4), easing: 'linear', fill: 'forwards' });
    flight.onfinish = function () {
      var c = centre(plane);
      flight.cancel();
      landed();
      confetti(c[0], c[1], colours);
    };
  }

  form.addEventListener('submit', function (e) {
    if (!window.fetch || !window.FormData) return;
    e.preventDefault();
    if (form.classList.contains('is-busy') || form.classList.contains('is-flying')) return;
    form.classList.remove('is-error');
    button.disabled = true;
    fold();
    form.classList.add('is-busy');
    var started = Date.now();
    fetch(form.action, { method: 'POST', body: new FormData(form), headers: { Accept: 'application/json' } })
      .then(function (r) { return r.json(); })
      .then(function (d) {
        // let the button finish folding and the plane rock a moment, even when the answer is quick
        setTimeout(function () {
          if (d.state === 'sent') fly();
          else fail(d.state === 'invalid' ? form.dataset.invalid : form.dataset.error);
        }, Math.max(0, 700 - (Date.now() - started)));
      })
      .catch(function () { fail(form.dataset.error); });
  });
})();
