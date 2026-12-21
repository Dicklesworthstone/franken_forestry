// node --test ingest/test_atlas_transect.mjs
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {runInNewContext} from "node:vm";

const code=readFileSync(new URL("./atlas_transect.js",import.meta.url),"utf8");
const {segment,shiftLimits,onStrip,alongLine}=runInNewContext(
  code+"\n({segment,shiftLimits,onStrip,alongLine})",
  {check:(ok,message)=>assert.ok(ok,message)}
);

test("cardinal bearings increase clockwise from grid north",()=>{
  for(const [x,y,bearing] of [[0,-3,0],[3,0,90],[0,3,180],[-3,0,270]]) {
    const line=segment([5,5],[5+x,5+y],3);
    assert.equal(line.bearing,bearing);
    assert.equal(alongLine(line,5+x,5+y),3);
    assert.equal(onStrip(line,5+x*2,5+y*2),false);
  }
  for(const args of [[[1,1],[1,1],3],[[0,0],[0.99,0],3],[[0,0],[1,1],0],[[1,1],[Infinity,1],3]]) {
    assert.throws(()=>segment(...args),/Invalid survey line/);
  }
});

test("the four exact corners and both end planes belong to either direction",()=>{
  const line=segment([10,20],[22,36],10);
  const reverse=segment([22,36],[10,20],10);
  for(const u of [-.005,0,.005,10,20,20.005]) {
    for(const v of [-5.005,-5,-4.995,0,4.995,5,5.005]) {
      const x=10+(3*u-4*v)/5,y=20+(4*u+3*v)/5;
      const include=u>=0 && u<=20 && Math.abs(v)<=5;
      assert.equal(onStrip(line,x,y),include);
      assert.equal(onStrip(reverse,x,y),include);
      assert.ok(Math.abs(alongLine(line,x,y)+alongLine(reverse,x,y)-20)<1e-8);
    }
  }
});

test("every whole-metre shift kept by the slider has both endpoints inside the grid",()=>{
  for(const a of [[0,0],[30,60],[7,42.25],[15.84,3.92],[2,60],[10,15]]) {
    for(const b of [[30,0],[0,60],[1.21,54.91],[7,43.25],[10,0],[17,3.92]]) {
      const line=segment(a,b,12);
      const [lo,hi]=shiftLimits(line,30,60);
      assert.ok(Number.isInteger(lo) && Number.isInteger(hi) && lo<=0 && hi>=0);
      for(let i=-70;i<=70;i++) {
        const contained=[a,b].every(([x,y])=>x+i*line.nx>=0 && x+i*line.nx<=30 &&
          y+i*line.ny>=0 && y+i*line.ny<=60);
        assert.equal(i>=lo && i<=hi,contained);
      }
    }
  }
});
