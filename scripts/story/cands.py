"""What a land's sheet has to cover: python3 cands.py QH [q|c|p|b]"""
import sys, re
import bparse
from qparse import load
from graph_data import LAND_OVERRIDE
KW={
 'PM':['Pomer','Undercroft','the Yard','Bell Tower','the Square','the Footing','Antechamber','harbour stair','Sparring Ring',"Warden's Chamber",'Arena Gate','first stone','the Tavern','the Market','the Dungeon'],
 'QV':['the Vale',"Queen's Vale",'Mlini','Black Mill',"Robbers' Wood",'the Sleeper','the Jaw','Old Lead Mine','the Spring',"Queen's Island",'monastery','hawthorn hill','vineyard','forest road','the Wood'],
 'QH':['Quarry Hills','Klesari','Dwarf Door','Lying Columns','Ridge Camp','Powder Mill','Under-Quarry','the Ribs','Nameless Barrow','red cut','White Face','marrow gallery','cart road','the quarry'],
 'SM':['Saltmarsh','Solila','Stake Road','Ship Graves','Dog-king',"Dukes' Islet",'Sunken Court','lagoon','salt pans','Pot Hall','reed','marsh','sea-gate'],
 'MI':['Mirine','the Arena',"Greeks' Camp",'Street of Tombs','the Baths','the Cistern','High Street',"Prefect's House",'Market of Men','aqueduct'],
 'PB':['the Brow','Drvar','the Grove','Griffin Cliffs','Thunder Stair','the Ring','the Tarn','the Eye','the Roots','High Pass',"Perun's Brow",'summit'],
 'US':['Unsworn Shore','the Shore','Vala',"Wreckers' Lights",'Siren Rocks','Brass Caves','Causeway','the Stack','white house'],
 'PO':['Ponor','Slapovi',"Hermit's Cave",'Dragon Pools','Hanging Bridge','the Mouth','the Maze',"Pit's Mouth",'the Sump','Statue Garden','Chain Hall','the Pit','the falls'],
 'FC':['Five Churches','the Watch','Assembly Mound','the School','the Knuckles','the field','five churches',"King's Road"],
}
code=sys.argv[1]; what=sys.argv[2] if len(sys.argv)>2 else 'qc'
if 'q' in what:
    for q in load():
        if LAND_OVERRIDE.get(q['id'],q['id'].split('-')[0])==code:
            print('%s | %s | %s | %s | OBJ %s\n   STEPS %s\n   REWARD %s | NEXT %s'%(q['id'],q['title'],q['kind'],q['giver'],q['obj'],q['steps'][:int(sys.argv[3]) if len(sys.argv)>3 else 430],q['reward'][:90],q['nexttxt'][:60]))
if 'c' in what:
    B=bparse.bestiary()
    for k,b in B.items():
        if any(w.lower() in b['post'].lower() for w in KW[code]):
            print('%-16s %-4s %-11s %-14s %-8s %s | %s | NEW %s'%(k,b['rank'],b['frame'],','.join(b['elems']),b['htxt'][:8],' '.join(b['fkeys']),b['post'][:230],b['new'][:50]))
if 'p' in what:
    for p in bparse.people():
        if code in sys.argv[3:]: pass
    
