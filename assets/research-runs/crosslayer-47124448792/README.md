# Cross-layer study run 47124448792 (first run, adaptive case not applied)

Kept as evidence. Cases K and T are valid. In case TA the tc filter meant to delay the relay's SYN-ACKs matched
no packets (`j*/tc-filter-last.txt` shows 0 packets in netem 10:), because u32 `nexthdr+13` resolves to offset
13 of the IP header when no header-length offset is declared. TA therefore equals T here and says nothing about
the adaptive relay. Fixed in the next run by matching the TCP flags at the absolute offset 33.
