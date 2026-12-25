(function () {
  var modal = document.getElementById("achModal");
  if (!modal) return;

  var img = document.getElementById("amImg");
  var cap = document.getElementById("amCap");
  var count = document.getElementById("amCount");
  var thumbs = document.getElementById("amThumbs");
  var title = document.getElementById("amTitle");
  var date = document.getElementById("amDate");
  var badge = document.getElementById("amBadge");
  var level = document.getElementById("amLevel");
  var big = document.getElementById("amBig");
  var desc = document.getElementById("amDesc");
  var team = document.getElementById("amTeam");
  var closeBtn = document.getElementById("amClose");
  var prevBtn = document.getElementById("amPrev");
  var nextBtn = document.getElementById("amNext");

  var photos = [];
  var at = 0;

  function showPhoto(idx) {
    if (!photos.length) return;
    at = ((idx % photos.length) + photos.length) % photos.length;
    var p = photos[at];
    img.src = p.src;
    img.alt = p.alt || "";
    cap.textContent = p.cap || p.alt || "";
    count.textContent = (at + 1) + " / " + photos.length;
    var btns = thumbs.querySelectorAll("button");
    for (var i = 0; i < btns.length; i++) {
      btns[i].classList.toggle("is-active", i === at);
      btns[i].setAttribute("aria-pressed", i === at ? "true" : "false");
    }
  }

  function openFromCard(card) {
    var dataNode = card.querySelector(".ach-full-data");
    var photoNodes = card.querySelectorAll("[data-photo]");
    photos = [];
    for (var i = 0; i < photoNodes.length; i++) {
      photos.push({
        src: photoNodes[i].getAttribute("data-photo") || "",
        alt: photoNodes[i].getAttribute("data-alt") || "",
        cap: photoNodes[i].getAttribute("data-cap") || ""
      });
    }

    title.textContent = (card.querySelector("h3") || {}).textContent || "";
    date.textContent = card.getAttribute("data-date") || "";
    badge.textContent = card.getAttribute("data-badge") || "";
    level.textContent = card.getAttribute("data-level") || "";
    big.textContent = card.getAttribute("data-big") || "";

    var fullDesc = dataNode ? dataNode.querySelector(".ach-full-desc") : null;
    var fullTeam = dataNode ? dataNode.querySelector(".ach-full-team") : null;
    desc.innerHTML = fullDesc ? fullDesc.innerHTML : "";
    if (fullTeam && fullTeam.textContent.trim()) {
      team.innerHTML = fullTeam.innerHTML;
      team.hidden = false;
    } else {
      team.innerHTML = "";
      team.hidden = true;
    }

    thumbs.innerHTML = "";
    photos.forEach(function (p, i) {
      var li = document.createElement("li");
      var b = document.createElement("button");
      b.type = "button";
      b.setAttribute("aria-label", p.alt || ("Photo " + (i + 1)));
      var ti = document.createElement("img");
      ti.src = p.src;
      ti.alt = p.alt || "";
      b.appendChild(ti);
      b.addEventListener("click", function () { showPhoto(i); });
      li.appendChild(b);
      thumbs.appendChild(li);
    });

    showPhoto(0);
    if (typeof modal.showModal === "function") {
      modal.showModal();
    } else {
      modal.setAttribute("open", "");
    }
  }

  document.addEventListener("click", function (e) {
    var btn = e.target.closest("[data-ach-open]");
    if (!btn) return;
    var card = btn.closest(".ach");
    if (card) openFromCard(card);
  });

  closeBtn.addEventListener("click", function () { modal.close(); });
  prevBtn.addEventListener("click", function () { showPhoto(at - 1); });
  nextBtn.addEventListener("click", function () { showPhoto(at + 1); });

  modal.addEventListener("keydown", function (e) {
    if (e.key === "ArrowRight") showPhoto(at + 1);
    else if (e.key === "ArrowLeft") showPhoto(at - 1);
  });
  modal.addEventListener("click", function (e) {
    if (e.target === modal) modal.close();
  });
})();
