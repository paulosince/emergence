import base64, csv, gzip, hashlib, json
from pathlib import Path
import nibabel as nib
import numpy as np
from scipy.ndimage import gaussian_filter
from skimage.measure import marching_cubes

p=Path(__file__).parent
atlas=nib.as_closest_canonical(nib.load(p/'structures.nii.gz'))
a=np.asanyarray(atlas.dataobj); aff=atlas.affine
include=(a>0)&~np.isin(a,[17,18,49,50,83,84,85])
volume=include.sum()*abs(np.linalg.det(aff[:3,:3]))
target=(425387-26985)*21731/33679
atlas_scale=(target/volume)**(1/3)
# Approximation for the preview only: midline of the brainstem and a transverse
# plane in the lower pons/upper medulla interval; not a neonatal CN segmentation.
origin=np.array([1.46875,-25.03125763,-17.00781631])
groups={
 'frontal':[36,37,79,80], 'parietal':[38,39,81,82],
 'temporal':[*range(5,17),*range(24,32),*range(51,63),*range(67,75)],
 'occipital':[22,23,65,66],'insula':[20,21,63,64], 'cingulo':[32,33,34,35,75,76,77,78],
 'profundo':[1,2,3,4,40,41,44,45,46,47,48], 'talamo':[42,43,86,87],
 'tronco':[19], 'ventriculos':[49,50]}
def enc(a):return base64.b64encode(np.ascontiguousarray(a).tobytes()).decode()
meshes=[]
for name,labels in groups.items():
 full=np.isin(a,labels)
 q=np.argwhere(full); low=np.maximum(q.min(0)-6,0); high=np.minimum(q.max(0)+7,a.shape)
 step=4 if name not in ('tronco','ventriculos') else 3
 crop=full[tuple(slice(u,v) for u,v in zip(low,high))]
 field=gaussian_filter(crop.astype('f4'),sigma=step*.44)[::step,::step,::step]
 verts,faces,_,_=marching_cubes(field,.37,allow_degenerate=False)
 xyz=(nib.affines.apply_affine(aff,verts*step+low)-origin)*atlas_scale
 assert len(xyz)<65536
 quant=np.round(xyz/.02).astype('<i2')
 meshes.append(dict(id=name,v=enc(quant),index=enc(faces.astype('<u2')),n=len(quant),tris=len(faces),volume_mm3=round(full.sum()*.125*atlas_scale**3,2)))
 idx=np.argwhere(include)
 ras=(nib.affines.apply_affine(aff,[idx.min(0),idx.max(0)])-origin)*atlas_scale
s={"schema":"emergence.sdom-map.v1","units":"mm","mesh_quantum_mm":.02,
 "target_tissue_mm3":round(target,2),"source_tissue_mm3":float(volume),
 "linear_factor_from_atlas":float(atlas_scale),"source_sha256":hashlib.sha256((p/'structures.nii.gz').read_bytes()).hexdigest(),
 "catalog":"https://www.templateflow.org/templates/dhcpVol/","doi":"https://doi.gin.g-node.org/10.12751/g-node.d2b353/",
 "license":"CC BY 4.0","reference":"Schuh et al., 40 semanas pós-menstruais; TemplateFlow dhcpVol",
 "bounds_mm":np.round(ras,2).tolist(),"meshes":meshes,
 "origin_atlas_mm":origin.tolist(),"cn_reference_mm3":15.485732949315597,
 "landmark_status":"posições de referência, não segmentação neonatal", 
 "nuclei_mm":[[-5.45,-5.72,.46],[6.85,-5.72,.46]],
 "pavilions_mm":[[-53,0,11],[53,0,11]],"microphones_mm":[[-50,1,10],[50,1,10]],
 "cochleae_mm":[[-42,0,10],[42,0,10]]}
with gzip.GzipFile(filename='',mode='wb',fileobj=(p/'mapa-sdom.json.gz').open('wb'),mtime=0) as f:
 f.write(json.dumps(s,separators=(',',':')).encode())
print([(m['id'],m['n'],m['tris'],m['volume_mm3']) for m in meshes])
print('gzip', (p/'mapa-sdom.json.gz').stat().st_size)
