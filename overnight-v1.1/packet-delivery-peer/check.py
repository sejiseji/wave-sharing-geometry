"""Analytic small-fixture check; does not import original simulator or use networking."""
from pathlib import Path
import csv, math, hashlib
base=Path(__file__).resolve().parent.parent/'packet-delivery-profile'
rows=list(csv.DictReader(open(base/'results/comparison.csv')))
assert len(rows)==18
def row(c,m):
    return next(r for r in rows if r['case']==c and r['mode']==m)
def check(c,m,lat,attempts,loss=0,retry=0,drop=0):
    r=row(c,m);n=len(lat);deadline=int(r['deadline_slots'])
    assert int(r['delivered'])==n and int(r['on_time'])==sum(t<=deadline for t in lat)
    assert int(r['attempts'])==attempts and int(r['failed_link_attempts'])==loss and int(r['retries_scheduled'])==retry and int(r['queue_drops'])==drop
    assert (int(r['p95_latency_slots']),int(r['max_latency_slots']))==(sorted(lat)[math.ceil(.95*n)-1],max(lat)) if n else (r['p95_latency_slots']==r['max_latency_slots']=='')
    print(c,m,'delivered',n,'attempts',attempts,'deadline pass',sum(t<=deadline for t in lat))
# Each of eight same-path unicasts waits in first one-frame-per-slot trunk;
# downstream has one arrival a slot, so arrival t=j+3. The union tree sends
# once over each of two trunk edges, then each of eight leaves simultaneously.
check('common_trunk_single','unicast',list(range(3,11)),24)
check('common_trunk_single','shared',[3]*8,10)
check('common_trunk_stream','unicast',[7*m+j+3 for m in range(4) for j in range(8)],96)
check('common_trunk_stream','shared',[3]*32,40)
# Four frames per slot, first-hop serialization two batches per message.
check('common_trunk_cap4','unicast',[m+j//4+3 for m in range(4) for j in range(8)],96)
check('common_trunk_cap4','shared',[3]*32,40)
# Shared loss on first link prevents all descendant deliveries.
check('common_loss_no_retry','unicast',list(range(4,11)),1+7*3,loss=1)
check('common_loss_no_retry','shared',[],1,loss=1)
# Retransmission enters tail at slot3; seven original copies ahead of it.
check('common_loss_retry','unicast',list(range(4,11))+[11],1+8*3,loss=1,retry=1)
check('common_loss_retry','shared',[6]*8,11,loss=1,retry=1)
# Queue=4 accepts first4 plus one extra on each later release.
check('common_queue_bound','unicast',[3,4,5,6,6,6,6],21,drop=25)
check('common_queue_bound','shared',[3]*32,40)
check('disjoint_star','unicast',[1]*8,8)
check('disjoint_star','shared',[1]*8,8)
check('alternate_plan_detour','unicast',[2]*8,16)
check('alternate_plan_detour','shared',[4]*8,11)
# One abstract header counted per attempted link-frame; background excluded.
for r in rows:
    a=int(r['attempts'])
    assert int(r['payload_link_B'])==1024*a
    assert int(r['frame_link_B'])==1056*a
    assert a==int(r['success_link_frames'])+int(r['failed_link_attempts'])
    assert int(r['planned'])==int(r['msgs'])*int(r['receivers'])
    assert int(r['missed'])==int(r['planned'])-int(r['on_time'])
    assert int(r['on_time'])<=int(r['delivered'])<=int(r['planned'])
print('all 18 accounting rows checked; 16 independently derived latency/loss fixtures')
print('source_sha256',hashlib.sha256((base/'compare.py').read_bytes()).hexdigest())
print('PASS')
