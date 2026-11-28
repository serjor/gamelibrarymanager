// The room of the page, and the choice of the language.
//
// The script holds no text. The things of the room read what they say from
// the list "The room, in words" (`.nojs`), thus a translation of the page is a
// translation of its HTML and nothing else. See TRANSLATING.md.
(function () {
  var root = document.documentElement;
  root.className = 'js';

  // ---- The language ------------------------------------------------------

  // Each language is a page beside this one: index.html is English, and
  // index.<tag>.html is a translation. The list of links in the header names
  // each one.
  var KEY = 'glm-language';
  var file = location.pathname.split('/').pop() || 'index.html';
  var match = /^index\.([A-Za-z0-9-]+)\.html$/.exec(file);
  var here = match ? match[1] : 'en';
  root.lang = here;

  var links = document.querySelectorAll('.langs a[hreflang]');
  for (var l = 0; l < links.length; l++) {
    var link = links[l];
    if (link.getAttribute('hreflang') === here) {
      link.setAttribute('aria-current', 'page');
    } else {
      link.removeAttribute('aria-current');
    }
    link.addEventListener('click', function () {
      try { localStorage.setItem(KEY, this.getAttribute('hreflang')); } catch (e) {}
    });
  }

  // On the English page, with no choice kept, the first language of the
  // browser selects its page if there is one.
  var kept = null;
  try { kept = localStorage.getItem(KEY); } catch (e) {}
  if (here === 'en' && !kept) {
    var wanted = ((navigator.languages && navigator.languages[0]) || navigator.language || '').toLowerCase();
    for (var w = 0; w < links.length; w++) {
      var tag = links[w].getAttribute('hreflang');
      var base = tag.toLowerCase().split('-')[0];
      if (tag !== 'en' && (wanted === tag.toLowerCase() || wanted.split('-')[0] === base)) {
        location.replace(links[w].getAttribute('href') + location.hash);
        return;
      }
    }
  }

  // ---- The downloads -----------------------------------------------------

  // Each link of the downloads opens the page of the latest release, and the
  // text names the file by its end: that is always true. When the browser can
  // ask GitHub, the link goes to the file of the latest release itself, and
  // the text gives its name. No number of a version is written in the page.
  var downloads = document.querySelectorAll('a[data-asset]');
  var release = document.querySelector('[data-release]');
  if (downloads.length && window.fetch) {
    fetch('https://api.github.com/repos/serjor/gamelibrarymanager/releases/latest', {
      headers: { Accept: 'application/vnd.github+json' }
    })
      .then(function (answer) { return answer.ok ? answer.json() : null; })
      .then(function (latest) {
        if (!latest || !latest.assets) return;
        for (var d = 0; d < downloads.length; d++) {
          var end = downloads[d].getAttribute('data-asset');
          for (var a = 0; a < latest.assets.length; a++) {
            var asset = latest.assets[a];
            if (asset.name.slice(-end.length) === end) {
              downloads[d].href = asset.browser_download_url;
              var name = downloads[d].querySelector('[data-asset-name]');
              if (name) name.textContent = asset.name;
              break;
            }
          }
        }
        if (release && latest.tag_name) {
          release.querySelector('[data-release-tag]').textContent = latest.tag_name;
          release.hidden = false;
        }
      })
      .catch(function () {});
  }

  // ---- The room ----------------------------------------------------------

  var DATA = {};
  var facts = document.querySelectorAll('.nojs li[data-id]');
  for (var f = 0; f < facts.length; f++) {
    var fact = facts[f];
    var entry = {
      name: fact.querySelector('[data-name]').textContent,
      kind: fact.getAttribute('data-kind'),
      text: fact.querySelector('[data-text]').textContent,
      verbs: {}
    };
    var said = fact.querySelectorAll('[data-verb]');
    for (var v = 0; v < said.length; v++) {
      entry.verbs[said[v].getAttribute('data-verb')] = said[v].querySelector('[data-text]').textContent;
    }
    DATA[fact.getAttribute('data-id')] = entry;
  }

  var speech = document.getElementById('speech');
  var sentence = document.getElementById('sentence');
  var verbs = document.querySelectorAll('.verb[data-verb]');
  var targets = document.querySelectorAll('.hot[data-id], .item[data-id]');

  // The word of a verb is the text of its button; data-verb is its key.
  function word(key) {
    for (var i = 0; i < verbs.length; i++) {
      if (verbs[i].getAttribute('data-verb') === key) return verbs[i].textContent;
    }
    return key;
  }

  var verb = 'Look at';
  var rest = sentence.textContent;

  function setVerb(v) {
    verb = v;
    rest = word(v) + ' ...';
    for (var i = 0; i < verbs.length; i++) {
      verbs[i].setAttribute('aria-pressed', String(verbs[i].getAttribute('data-verb') === v));
    }
    sentence.textContent = rest;
  }

  function say(text, kind) {
    speech.className = 'speech speech-' + kind;
    speech.textContent = text;
  }

  function preview() {
    sentence.textContent = word(verb) + ' ' + DATA[this.getAttribute('data-id')].name;
  }

  function leave() {
    sentence.textContent = rest;
  }

  for (var i = 0; i < verbs.length; i++) {
    verbs[i].addEventListener('click', function () {
      setVerb(this.getAttribute('data-verb'));
    });
  }

  for (var j = 0; j < targets.length; j++) {
    var el = targets[j];
    var known = DATA[el.getAttribute('data-id')];
    if (!known) continue;
    // A thing of the room has the name of its language.
    if (el.classList.contains('hot')) el.setAttribute('aria-label', known.name);
    el.addEventListener('click', function () {
      var d = DATA[this.getAttribute('data-id')];
      rest = word(verb) + ' ' + d.name;
      sentence.textContent = rest;
      say((d.verbs && d.verbs[verb]) || d.text, d.kind);
    });
    el.addEventListener('mouseenter', preview);
    el.addEventListener('focus', preview);
    el.addEventListener('mouseleave', leave);
    el.addEventListener('blur', leave);
  }
})();
