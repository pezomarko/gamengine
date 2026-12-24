"""TripoSR asks for `torchmcubes` (MPL-2.0, built from source with a C++ toolchain). This
stands in for it with PyMCubes (BSD-3-Clause, a wheel): the one function TripoSR calls, on
the CPU, with torchmcubes' order of axes."""
import mcubes
import numpy as np
import torch


def marching_cubes(vol, thresh):
    verts, faces = mcubes.marching_cubes(vol.detach().float().cpu().numpy(), float(thresh))
    verts = np.ascontiguousarray(verts[:, ::-1]).astype(np.float32)
    return torch.from_numpy(verts), torch.from_numpy(faces.astype(np.int64))
