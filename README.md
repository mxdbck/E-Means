[![AI:0 ZERO](https://img.shields.io/badge/AI-ZERO-grey?style=flat&logoSize=auto&labelColor=13171f)](https://0rwx.com)

Learning-focused implementation of the [E-Means algorithm](https://e-means.github.io) in pure rust **without any LLM assistance** and **without the use of any external library**.

No, LLMs were not even used to check the code is correct or to help when I was stuck so there is likely more than one bug in the code and it is slower than it could be. But still, the results are somewhat interesting.

![Alt text](loss.svg)

***Their result of a lower loss at a about 10x fewer iterations is independently reproduced.***

Run :
```bash
cargo run --release --example gaussians
```
to reproduce.

Some interesting things that had to be implemented due to the "no external library rule" :
- Pseudo-random number generation
- Uniform number sampling in [0,1]
- Normal distribution sampling
- Random subset permutation sampling

TODO :
- Dead-cluster rivival : Only missing ingredient to implement the full algorithm

Note : in comments and variable names may have used "centroid" and "cluster" interchangeably.
