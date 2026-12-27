# Hard needs of every quest: "ID: need, need | alternatives a/b ; other gates in words"
NEEDS_TXT = '''
PM-C3: ; the Warden put down
PM-C4: PM-C3/PM-E1
PM-C5: PM-C4, QV-H4 ; one proof for each of five visits (section 14)
PM-L2: PM-L1
PM-L3: ; a feather of the Firebird, at the Arena
PM-L4: PM-C7 ; the Latin letters
PM-L6: PM-L1 ; the people's letters; any feast of the year
PM-E3: MI-H3
PM-E6: PM-L3 ; the feather given to Zlata
PM-A2: PM-A1
PM-A4: PM-A2 ; twelve sworn
PM-B2: PM-B1
PM-B17: PM-B2
PM-B18: PM-B17, GV-R3
PM-B4: PM-B3
PM-B19: PM-B4, PO-H4
PM-B20: PM-B19, FC-D5
PM-B6: PM-B5
PM-B21: PM-B6
PM-B22: PM-B21, GV-R6
PM-B8: PM-B7
PM-B23: PM-B8
PM-B24: PM-B23, GV-R3
PM-B10: PM-B9
PM-B25: PM-B10
PM-B26: PM-B25, FC-W2
PM-B27: PM-B11
PM-B12: PM-B27, FC-W2
PM-B28: PM-B12 ; before the muster
PM-B14: PM-B13
PM-B29: PM-B14
PM-B30: PM-B29, GV-R3
PM-B16: PM-B15
PM-B31: PM-B16
PM-B32: PM-B31, GV-R4
PM-F1: PM-B5/QH-S3 ; the Warden put down
PM-F2: PM-F1
PM-F3: PM-F2
PM-F4: PM-F3
PM-F5: PM-F4
QV-S2: QV-S1
QV-S3: QV-S2
QV-S4: QV-S3, QV-H3
QV-S5: QV-S4, QV-H4
QV-H1: QV-S2/PM-C4
QV-H2: QV-H1
QV-H3: QV-H2
QV-H4: QV-H3 ; by night
QV-T1: ; a reader of Latin (PM-C7), one's own or a friend's
QV-F2: QV-F1
QV-F3: QV-F1
QV-F4: QV-F3, PM-F3, QH-F3, SM-F3, MI-F3, PB-F3, US-F3, PO-F3
QH-S1: ; the kobolds' knock (QV-T6), or three days at the market with a bare face
QH-S2: QH-S1
QH-S3: QH-S2 ; the king's leave
QH-S4: QH-S3
QH-S5: QH-S4
QH-S6: QH-S5
QH-J1: QH-S6
QH-J2: ; the Outcasts put down
QH-J3: QH-S1 ; alone
QH-F2: QH-F1
QH-F3: QH-F2
SM-S2: SM-S1
SM-S3: SM-S2
SM-S4: SM-S3 ; the year's lowest tide, or the sea-gate shut (SM-H2)
SM-H1: SM-S1/PM-C5
SM-H2: SM-H1
SM-H3: SM-H2
SM-H4: SM-H3
SM-T2: ; the turn of the tide
SM-F2: SM-F1, SM-S3
SM-F3: SM-F2
MI-H1: ; the Latin letters (PM-C7), or Vladislav beside you
MI-H2: MI-H1 ; by night
MI-H3: MI-H2
MI-H4: MI-H3
MI-H5: MI-H4
MI-T2: ; the night the dead are fed; twelve carriers
MI-T6: ; the night the dead are fed
MI-F2: MI-F1, PM-C7 ; the Latin letters
MI-F3: MI-F2
PB-S2: PB-S1 ; a storm of the kams' drumming
PB-S3: PB-S2
PB-S4: PB-S3 ; the Thunderer's day
PB-J1: PB-S3
PB-J2: PB-S3 ; a second acorn (PB-S2 again)
PB-K2: PB-K1
PB-K5: PB-K1 ; twelve, or every party there
PB-K3: PB-K5
PB-K4: PB-K3 ; the drums of all nine banks silenced
PB-T1: PB-S1
PB-T6: PB-S3
PB-T7: PB-T4
PB-F1: PB-T3
PB-F2: PB-F1, PB-J2
PB-F3: PB-F2
US-H1: PM-C5, QV-H4, SM-H4, MI-H5 ; the chamberlain has named Pribigoj
US-H2: US-H1
US-H3: US-H2
US-H4: US-H3, MI-H5/PM-L4
US-H5: US-H4
US-T7: ; a crossing to the Stack (US-T5, US-T6 or the tithe-boat); a sack of Solila's salt
US-T8: US-T1 ; a pearl of the reef (US-F2); sea fire from the Greeks' Camp
US-F2: US-F1
US-F3: US-F2
PO-S2: PO-S1
PO-S3: PO-S2
PO-S4: PO-S3
PO-S5: PO-S4 ; twelve
PO-H1: PM-C5, QV-H4, SM-H4, MI-H5, US-H5 ; the chamberlain has named Vitomisl
PO-H2: PO-H1, PO-S5
PO-H3: PO-H2
PO-H4: PO-H3
PO-T4: ; Vida's red thread; a block of Solila's salt
PO-F1: PO-T4
PO-F2: PO-F1
PO-F3: PO-F2
FC-W2: FC-W1
FC-W3: FC-W2
FC-D1: FC-W2, QV-H4 ; the seal
FC-D2: FC-W2, SM-H4 ; the sceptre
FC-D3: FC-W2, MI-H5 ; the charter; a reader of the people's letters (PM-L1), or Vladislav (MI-T5)
FC-D4: FC-W2, US-H5 ; the banner
FC-D5: FC-W2, PO-H4 ; the crown's cross
FC-N1: FC-D1, FC-D2, FC-D3, FC-D4, FC-D5 ; many; the Widows' Book (PM-K2) for the word's way
FC-N2: FC-W2, PM-B10/FC-R5 ; a name to read; an Elder's PM-B12 and a Sorceress's PM-B26 come first
FC-N3: FC-D5 ; one party at the crossbows
FC-N4: FC-W1 ; by day, once a week
FC-R1: FC-N1 ; twelve, sworn, all six elements among them
FC-R2: FC-R1 ; twelve
FC-R3: FC-R2 ; twelve
FC-R4: FC-R3
FC-R5: FC-R2
GV-C1: FC-R4 ; twelve
GV-C2: GV-C1
GV-R1: ; the calendar
GV-R2: ; the calendar: on that day the Watch and the road are open to everyone sworn
GV-R3: GV-R2
GV-R4: GV-R3
GV-R5: GV-R4
GV-R6: GV-R5
GV-R7: ; after the battle; open to those who came late
YR-1: ; the turn of the year
YR-2: ; the day winter ends
YR-3: ; the Green Rider's day
YR-4: ; midsummer night
YR-5: ; the Thunderer's day
YR-6: ; the night the dead are fed
'''
LAND_OVERRIDE = {'PM-B2':'QV','PM-B17':'SM','PM-B18':'GV','PM-B4':'MI','PM-B20':'FC','PM-B6':'QH','PM-B21':'US','PM-B22':'GV',
 'PM-B7':'QV','PM-B8':'QV','PM-B23':'PB','PM-B24':'GV','PM-B10':'QV','PM-B25':'PO','PM-B26':'FC','PM-B11':'SM','PM-B27':'PO',
 'PM-B12':'FC','PM-B29':'PB','PM-B30':'GV','PM-B16':'US','PM-B31':'US','PM-B32':'GV','PM-B14':'PM'}
BODY = {}
for body,ids in {'Soldier':[1,2,17,18],'Veteran':[3,4,19,20],'Brute':[5,6,21,22],'Huntress':[7,8,23,24],'Sorceress':[9,10,25,26],
                 'Elder':[11,27,12,28],'Whelp':[13,14,29,30],'Thief':[15,16,31,32]}.items():
    for i in ids: BODY['PM-B%d'%i]=body
STONES = ['QV-S5','QH-S6','SM-S4','PB-S3','PO-S5']
HANDS = ['QV-H4','SM-H4','MI-H5','US-H5','PO-H4']
LANDNAME = {'PM':'Pomer','QV':"Queen's Vale",'QH':'Quarry Hills','SM':'The Saltmarsh','MI':'Mirine','PB':"Perun's Brow",'US':'The Unsworn Shore','PO':'The Ponor','FC':'The Five Churches','GV':'Gvozd','YR':'The year'}
GATE = {'PM':'the character arrives','QV':'sworn','QH':'sworn','SM':'one stone','MI':'one stone','PB':'two stones','US':'two stones','PO':'two stones',
        'FC':'five stones and the Five Hands','GV':'the calendar','YR':'its feast'}
def parse_needs():
    N={}; T={}
    for ln in NEEDS_TXT.strip().split('\n'):
        qid,rest=ln.split(':',1)
        qs,_,tok=rest.partition(';')
        groups=[g.strip().split('/') for g in qs.split(',') if g.strip()]
        N[qid.strip()]=groups; T[qid.strip()]=tok.strip()
    return N,T
