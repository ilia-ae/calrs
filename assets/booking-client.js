/* ilia fork (src/web/booking_client.rs): fills the booking form's hidden
 * client fields with what any page can read without asking: the browser's
 * languages, the device's time zone and clock, the screen, touch and the
 * colour scheme. No prompt, no storage, no network request, no fingerprint
 * hash. The host sees it next to the booking; the server checks every value
 * again and drops what does not fit. Works in the embedded widget too. */
(function () {
  'use strict';

  function fill(form) {
    function set(name, value) {
      var el = form.querySelector('input[name="' + name + '"]');
      if (el && value !== undefined && value !== null) el.value = String(value);
    }
    try {
      var langs = navigator.languages && navigator.languages.length
        ? Array.prototype.slice.call(navigator.languages, 0, 10)
        : (navigator.language ? [navigator.language] : []);
      set('cl_langs', langs.join(','));
    } catch (e) { /* not available */ }
    try {
      set('cl_tz', Intl.DateTimeFormat().resolvedOptions().timeZone || '');
    } catch (e) { /* not available */ }
    try {
      var s = window.screen;
      if (s && s.width && s.height) {
        var dpr = Math.round((window.devicePixelRatio || 1) * 100) / 100;
        set('cl_screen', s.width + 'x' + s.height + '@' + dpr);
      }
    } catch (e) { /* not available */ }
    try {
      set('cl_touch', (navigator.maxTouchPoints || 0) > 0 ? '1' : '0');
    } catch (e) { /* not available */ }
    try {
      if (window.matchMedia) {
        set('cl_scheme', window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
      }
    } catch (e) { /* not available */ }
    set('cl_now', Date.now());
  }

  function init() {
    var marks = document.querySelectorAll('input[name="cl_now"]');
    for (var i = 0; i < marks.length; i++) {
      var form = marks[i].form;
      if (!form || form.getAttribute('data-calrs-client') === 'on') continue;
      form.setAttribute('data-calrs-client', 'on');
      fill(form);
      // The clock when the form is sent, also when a script sends it with
      // form.submit() (no submit event, but a formdata one).
      form.addEventListener('submit', function (e) {
        try {
          var el = e.target.querySelector('input[name="cl_now"]');
          if (el) el.value = String(Date.now());
        } catch (x) { /* keep the load-time value */ }
      }, true);
      form.addEventListener('formdata', function (e) {
        try { e.formData.set('cl_now', String(Date.now())); } catch (x) { /* keep it */ }
      });
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
