const fs=require('node:fs'),vm=require('node:vm'),crypto=require('node:crypto')
const html=fs.readFileSync(process.argv[2]||'PULSE_SEED.html','utf8')
if(crypto.createHash('sha256').update(html).digest('hex')!=='ba933c9a43b159a3a47c1252ae95dec7141264597a245d7aa7b153240da38ab1')throw Error('Different prototype')
const js=html.split('<script>')[1].split('</script>')[0]
function test(name,expr){
 const els={},fake=()=>({value:'',classList:{add(){},remove(){},toggle(){}},style:{},querySelector(){return null},focus(){},setAttribute(){},showModal(){this.open=true},close(){this.open=false}})
 const ctx={innerWidth:1440,window:{},setInterval(){},setTimeout(){},clearTimeout(){},document:{body:fake(),getElementById(id){return els[id]??=fake()},addEventListener(){}}}
 console.log(name,JSON.stringify(vm.runInNewContext(js+'\n;(()=>{'+expr+'})()',ctx)))
}
test('T01',`const d=scan.map(([x,y])=>100*(y/Math.exp(x)-1));return [d.length,d.filter((v,i)=>i%2===0).length,Math.max(...d.filter((v,i)=>i%2===0).map(Math.abs)),d.filter(v=>Math.abs(v)>.2).length,scan[d.findIndex(v=>Math.abs(v)>.2)][0],Math.max(...d)]`)
test('T02',`return Object.values(graphs).map(([p,e])=>[Object.keys(p).length,e.length,e.every(([a,b])=>!!(rec[a]&&rec[b]&&p[a]&&p[b]))])`)
test('T03',`act('view:0');return [L.projects.length,($('map').innerHTML.match(/class="node"/g)||[]).length,L.edges.filter(e=>e.on).length,!!$('map').innerHTML.includes('project:4')]`)
test('T04',`let n=L.jobs.filter(x=>x.s==='done').length;act('rx:open:F-042');act('rx:send:4');return [n,L.jobs.filter(x=>x.s==='done').length,L.jobs.at(-1).agent,L.signals[0].state||'pending']`)
test('T05',`act('rx:open:F-057');act('rx:send:4');act('dismiss:0');return [L.signals[0].state,propagation('F-057').includes('Sent to inbox')]`)
test('T06',`act('rx:open:F-057');act('rx:send:4');let n=L.jobs.length;act('review:0');act('review:0');return [L.jobs.length-n,L.jobs.at(-1).object,L.jobs.at(-1).p]`)
test('T07',`act('rx:locate:13');act('rx:ask:D-031');$('queryX').value='check';$('whoX').value='Codex';act('rx:queue');let j=L.jobs.at(-1);act('view:4');act('rx:point:0');act('view:1');act('job:4');act('rx:open:'+j.object);return [j.snapshot,doc,scan[point][0]]`)
test('T08',`act('rx:revision:3');act('rx:ask:C-017');$('queryX').value='check';act('rx:queue');let j=L.jobs.at(-1);act('rx:open:'+j.object);return [j.snapshot,doc,rec[doc][3]]`)
test('T09',`let n=L.signals.length;enqueue(4,'Format README','Codex');let j=L.jobs.at(-1);finish(L,j);finish(L,j);return [L.signals.length-n,L.edges[L.signals[0].edge].label]`)
test('T10',`let before=L.jobs.length;act('rx:open:F-042');act('rx:send:4');act('review:0');const j=L.jobs.at(-1);return [L.jobs.length-before,j.object,L.projects[j.p].n,j.source,L.jobs[j.source].object]`)
test('T11',`let n=JSON.stringify(graphs.Projects);act('add');$('label').value='NEW';$('q').value='demo';act('create');return [L.projects.length,n===JSON.stringify(graphs.Projects)]`)
test('T12',`act('rx:locate:13');act('rx:series:Coarse');return [point,scan[point][0],scan[point][3]]`)
test('T13',`act('rx:open:Data');parseX('a;b\\n1;2\\n3;4');let k=imports.rows.length;parseX('a,b\\n1,');return [k,!!$('errCSV').textContent,scan.length]`)
test('T14',`act('rx:mode:Projects');act('rx:open:SEED');act('rx:open:Graph');return mode`)
test('T15',`return [rec['C-017'][3],graphs.Evidence[1].some(([a,b])=>a==='EXP-03'&&b==='R-041'),detailX('R-041')[0].includes('EXP-03')]`)
