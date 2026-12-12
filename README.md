# Network Calculus: study guide

Original companion to Jean-Yves Le Boudec and Patrick Thiran, *Network Calculus: A Theory of Deterministic Queuing Systems for the Internet*, Springer, LNCS 2050, 2001; ISBN 978-3-540-42184-9, [DOI 10.1007/3-540-45318-0](https://doi.org/10.1007/3-540-45318-0). Independent of the authors and publisher.

Start with [the study map and labs](start.md) or the [chapter index](CHAPTERS.md). The nine chapters retain the first print edition's section numbering and order, checked against the [contemporaneous TUM library transcription](https://groups.google.com/g/tum.bib.infomath.neuerwerbungen.buecher/c/nugs2O8fLk0) and Springer's chapter list. Headings, explanations, diagrams and exercises here are original. The [authors' living online version](https://leboudec.github.io/netcal/) has later revisions, especially in Chapters 2, 6 and 7; it is a useful supplement, not this guide's section map. The license here applies only to the original companion material, not to the textbook or the authors' online edition.

## Read locally

```sh
python3 -m http.server 8000
```

Open http://localhost:8000/. The sidebar and chapter list come from one manifest. The page fetches pinned Markdown, sanitization and syntax-highlighting scripts via CDN; the Markdown and labs can be read offline without the browser reader. Canonical GitHub Pages path if deployed: [network_calculus](https://reverse-distill-computer-textbooks.github.io/network_calculus/). This repository does not enable Pages.

## Run and verify

```sh
python3 examples/python/minplus.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/rust/minplus.rs -o /tmp/netcal
/tmp/netcal
rustc --edition=2021 --test examples/rust/minplus.rs -o /tmp/netcal-test
/tmp/netcal-test
```

The labs use standard libraries only. Tests check finite algebra against split inequalities, tandem compositions against exact curves, and bounded slotted service against an independent FIFO service calendar. These are educational checks, not measurements of a network or a proof for arbitrary packet schedulers.

See [LICENSE](LICENSE).
