/** Runs before paint: opts the page into entrance motion, with a way back out. */
export const motionBootstrap = `(function(){var d=document.documentElement;d.classList.add('js');setTimeout(function(){if(!d.classList.contains('motion'))d.classList.remove('js')},2500)})();`;
