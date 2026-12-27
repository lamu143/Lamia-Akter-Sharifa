(function () {
  var printBtn = document.getElementById("cvPrint");
  if (printBtn) {
    printBtn.addEventListener("click", function () {
      window.print();
    });
  }
})();
