import assert from 'node:assert/strict';
import {segdist} from './ingresso.mjs';
const e=[0,0,0],x=[3,0,0];
assert.equal(segdist(e,x,[1,-1,0],[1,1,0]),0);
assert.equal(segdist(e,x,[1,-1,2],[1,1,2]),4);
assert.equal(segdist(e,x,[0,2,0],[3,2,0]),4);
assert.equal(segdist(e,e,[1,2,0],[3,2,0]),5);
assert.equal(segdist(e,x,[4,2,0],[5,2,0]),5);
assert.equal(segdist(e,e,[0,2,0],[0,2,0]),4);
